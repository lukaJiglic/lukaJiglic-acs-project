"""The PPO update of spec 007.

Pieces, each tested on its own:
- `gae`: generalised advantage estimation per seat-deal, the reward only at the end.
- `realised_return`: what the deal really paid, at every decision.
- `clipped_policy_loss`, `policy_entropy`, `value_error`.
- `partner_loss`, `card_location_loss`: the auxiliary losses.
- `compute_losses`: all parts and their weighted total.
- `update`: epochs of minibatches of seat-deals.
- `EntropyController`: one entropy weight per phase, steered toward a target entropy (spec 008).
- `rollout_stats`, `deal_stats`, `round_stats`, `possible_places`, `possible_partners`: the monitors.

No hyperparameter has a default here. All come from the config's [ppo] table.
"""

from __future__ import annotations

from dataclasses import dataclass

import numpy as np
import torch
import torch.nn.functional as F

from . import contract as C
from .model import Outputs
from .rollout import Minibatch, SeatDeals  # noqa: F401  (Minibatch is part of this module's interface)

# --------------------------------------------------------------------------
# Returns and advantages
# --------------------------------------------------------------------------


def gae(value, valid, reward, gamma, lam):
    """Generalised advantage estimation for padded seat-deals.

    value (G, S, P): the critic's value at each decision, per score part.
    valid (G, S): False on padding. reward (G, P): paid once, after the last decision.
    Returns (advantage, lambda_return), both (G, S, P), zero on padding.

    A seat-deal is one row. Nothing is read across rows or past a row's last
    decision, so nothing leaks from one deal into another.
    """
    g, s, p = value.shape
    lengths = valid.sum(dim=1)
    advantage = torch.zeros_like(value)
    next_value = value.new_zeros(g, p)
    next_advantage = value.new_zeros(g, p)
    for k in reversed(range(s)):
        last = (lengths - 1 == k)[:, None]
        live = valid[:, k][:, None]
        delta = torch.where(last, reward, gamma * next_value) - value[:, k]
        here = delta + gamma * lam * torch.where(last, torch.zeros_like(next_advantage), next_advantage)
        here = torch.where(live, here, torch.zeros_like(here))
        advantage[:, k] = here
        next_value = value[:, k]
        next_advantage = here
    lambda_return = torch.where(valid[:, :, None], advantage + value, torch.zeros_like(value))
    return advantage, lambda_return


def realised_return(valid, reward, gamma):
    """The discounted reward of the deal at every decision of the seat-deal: (G, S, P)."""
    s = valid.shape[1]
    lengths = valid.sum(dim=1)
    steps_to_end = (lengths[:, None] - 1 - torch.arange(s, device=valid.device)[None, :]).clamp(min=0)
    discount = torch.as_tensor(gamma, dtype=reward.dtype, device=reward.device) ** steps_to_end
    return torch.where(valid[:, :, None], discount[:, :, None] * reward[:, None, :], torch.zeros(()).to(reward))


def prepare(deals: SeatDeals, cfg_ppo: dict) -> None:
    """Compute advantages and return targets of a batch of finished seat-deals, once per update.

    With `shaping_weight` w above 0 (spec 038, D274, D283), the policy's advantage gains the push
    S + Phi: the shaping term S of `shaping_terms` without its part -Phi, which depends on the
    state alone; its expected gradient is 0 before normalisation and clipping. The critic's
    target and the realised return stay unshaped.
    """
    value = torch.from_numpy(deals.value)
    valid = torch.from_numpy(deals.valid)
    parts = torch.from_numpy(deals.parts)
    advantage, lambda_return = gae(value, valid, parts, cfg_ppo["gamma"], cfg_ppo["gae_lambda"])
    deals.advantage = advantage.sum(dim=-1).numpy()  # the policy uses the sum over the score parts
    deals.lambda_return = lambda_return.numpy()
    deals.realised = realised_return(valid, parts, cfg_ppo["gamma"]).numpy()
    weight = float(cfg_ppo.get("shaping_weight", 0.0))
    deals.shaping = None
    if weight != 0.0:
        if deals.potential is None:
            raise ValueError("shaping_weight is above 0 but the seat-deals carry no potential")
        f, s = shaping_terms(deals.potential, deals.valid, weight, cfg_ppo["gamma"] * cfg_ppo["gae_lambda"])
        phi = shaping_phi(deals.potential, deals.valid, weight)
        deals.shaping = (f, s, phi)
        deals.advantage = (deals.advantage + s + phi).astype(deals.advantage.dtype)  # D283


def shaping_phi(potential, valid, weight: float):
    """Phi = weight x potential / 50 on the decisions, 0 on padding; (G, S) float64."""
    return np.where(np.asarray(valid, dtype=bool), np.asarray(potential, dtype=np.float64) * (weight / 50.0), 0.0)


def shaping_terms(potential, valid, weight: float, lam: float):
    """The shaping of spec 038 (readings 7 to 9, D274, D275) for padded seat-deals.

    potential (G, S): the seat's potential in points at each decision; valid (G, S): a prefix
    of each row. Phi = weight x potential / 50; Phi after the seat's last decision is 0.
    F_k = Phi_{k+1} - Phi_k; S_k = sum over j >= k of lam^(j-k) F_j (lam is gamma x lambda,
    and gamma is 1). Returns (F, S), both (G, S) float64, zero on padding.
    """
    valid = np.asarray(valid, dtype=bool)
    phi = shaping_phi(potential, valid, weight)
    after = np.zeros_like(phi)
    after[:, :-1] = phi[:, 1:]  # padding past the last decision is 0: Phi after it is 0
    f = np.where(valid, after - phi, 0.0)
    s = np.zeros_like(f)
    running = np.zeros(f.shape[0])
    for k in reversed(range(f.shape[1])):
        running = f[:, k] + lam * running
        s[:, k] = np.where(valid[:, k], running, 0.0)
    return f, s


def shaping_stats(deals: SeatDeals) -> dict:
    """The monitors of spec 038, criterion 9, after `prepare`. All 0 without shaping.

    shaping/mean_abs: the mean |F| over the decisions. shaping/sum_abs_max: the largest
    |sum of F| of a seat-deal (0 when Phi at a seat's first decision is 0). shaping/adv_mean_abs:
    the mean |S|, the term of reading 9 b. shaping/push_mean_abs: the mean |S + Phi|, the term
    the advantage gains (D283): S without its part -Phi, which depends on the state alone and
    moves no expected gradient. With lambda 1 the push is 0.
    """
    shaping = getattr(deals, "shaping", None)
    if shaping is None:
        return {"shaping/mean_abs": 0.0, "shaping/sum_abs_max": 0.0, "shaping/adv_mean_abs": 0.0, "shaping/push_mean_abs": 0.0}
    f, s, phi = shaping
    v = deals.valid
    return {
        "shaping/mean_abs": float(np.abs(f[v]).mean()),
        "shaping/sum_abs_max": float(np.abs(f.sum(axis=1)).max()),
        "shaping/adv_mean_abs": float(np.abs(s[v]).mean()),
        "shaping/push_mean_abs": float(np.abs(s[v] + phi[v]).mean()),
    }


# --------------------------------------------------------------------------
# Loss parts
# --------------------------------------------------------------------------


def clipped_policy_loss(logp_new, logp_old, advantage, clip, weight):
    """PPO's clipped surrogate, as a loss (to minimise), averaged over the decisions.

    weight: None, or one factor per decision (spec 039: 0 for a guided bid during the warm-up).
    A decision of weight 0 adds nothing and still counts in the mean's denominator, so the other
    decisions keep the size of their terms.
    """
    ratio = torch.exp(logp_new - logp_old)
    surrogate = torch.minimum(ratio * advantage, ratio.clamp(1.0 - clip, 1.0 + clip) * advantage)
    if weight is not None:
        surrogate = surrogate * weight
    return -surrogate.mean()


# Spec 039, criterion 19: the advantage of a guided action is cut to this many standard deviations.
ANCHOR_CUT = 3.0


@dataclass(frozen=True)
class GuidedLoss:
    """How the guided contract's bid is learnt (spec 039, part 5)."""

    slot: int  # the contract's action slot
    anchored: bool  # the anchored loss (criterion 19); False: the clipped loss for every action
    floor: float  # criterion 21: the probability under which a picked hand's bid is lifted
    floor_weight: float  # 0: no floor


def guided_policy_loss(logp, log_probs, old, advantage, clip, weight, rule: GuidedLoss, guided, picked, bid_old):
    """The policy loss of a minibatch with guided bids, and the part the guided contract adds to it.

    Over n decisions: logp and old are the new and the stored log-probability of the action
    taken, log_probs (n, slots) the new ones of every slot. guided: a guided bid or naming.
    picked: a first bid on a hand that passes the score; there bid_old is the stored
    log-probability of the contract.

    Why not the clipped loss (spec 039, Results, part 4): a guided bid is stored with a tiny
    probability, so its ratio is far above 1 after a small rise. The push up is then clipped, the
    push down of a bid with a negative advantage is not and grows with the ratio. After a fall the
    ratio is near 0 and nothing pushes the bid back.

    Anchored, with step = new - stored: a guided action adds -A step + step²/2. It is lowest at a
    step of A, the advantage cut to +-ANCHOR_CUT, and pulls as hard from below as from above. A
    picked hand that was not guided adds step²/2 on the contract's slot, so the bid is held there.
    The floor adds floor_weight x (log floor - log-probability) on a picked hand under the floor.
    Every term counts in the same mean over all decisions as the clipped loss.
    """
    if not rule.anchored and rule.floor_weight == 0.0:
        return clipped_policy_loss(logp, old, advantage, clip, weight), logp.new_zeros(())
    bid = log_probs[:, rule.slot]
    part = logp.new_zeros(())
    if rule.anchored:
        # The guided rows leave the clipped loss: a ratio of 1 there, so that nothing can overflow.
        ones = torch.ones_like(old) if weight is None else weight
        clipped = clipped_policy_loss(
            torch.where(guided, old, logp), old, advantage, clip, torch.where(guided, torch.zeros_like(ones), ones)
        )
        step = torch.where(guided, logp - old, torch.zeros_like(logp))
        pull = advantage.clamp(-ANCHOR_CUT, ANCHOR_CUT)
        held = torch.where(picked & ~guided, bid - bid_old, torch.zeros_like(logp))
        part = part + ((0.5 * step**2 - pull * step) * ones + 0.5 * held**2).sum() / len(logp)
    else:
        clipped = clipped_policy_loss(logp, old, advantage, clip, weight)
    if rule.floor_weight > 0.0:
        under = torch.where(picked, float(np.log(rule.floor)) - bid, torch.zeros_like(logp)).clamp(min=0.0)
        part = part + rule.floor_weight * under.sum() / len(logp)
    return clipped + part, part


def policy_entropy(log_probs, mask):
    """Entropy of each masked policy row."""
    return -(log_probs.exp() * log_probs.masked_fill(~mask, 0.0)).sum(dim=-1)


def value_error(prediction, target, form, delta):
    """Error of a value prediction, element by element.

    form "huber": quadratic up to `delta`, linear beyond, so one very large
    reward cannot dominate the gradient. form "mse": the squared error.
    """
    if form == "huber":
        return F.huber_loss(prediction, target, reduction="none", delta=delta)
    if form == "mse":
        return (prediction - target) ** 2
    raise ValueError(f"unknown value_loss '{form}': use 'huber' or 'mse'")


def partner_loss(logits, target):
    """Cross-entropy of the partner-seat head, skipped where the target is "none".

    logits (n, 4), target (n,). Returns (loss, number of decisions counted).
    With nothing to count the loss is 0.
    """
    keep = target != C.PARTNER_NONE
    count = keep.sum()
    # No branch on the count: reading it would make the GPU wait at every minibatch.
    each = F.cross_entropy(logits, torch.where(keep, target, torch.ones_like(target)), reduction="none")
    return (each * keep).sum() / count.clamp(min=1), count


def card_location_loss(logits, target, unseen):
    """Cross-entropy of the card-location head over the unseen cards only (state block F4).

    logits (n, 54, 4), target (n, 54), unseen (n, 54) bool. Returns (loss, number of cards counted).
    With nothing to count the loss is 0.
    """
    count = unseen.sum()
    each = F.cross_entropy(logits.flatten(0, -2), target.flatten(), reduction="none").view(target.shape)
    return (each * unseen).sum() / count.clamp(min=1), count


def evaluate(net, critic, batch: Minibatch):
    """The actor's outputs and the critic's value for a minibatch, both (B, S, ...).

    The actor gets tokens, state and mask. Only the critic gets the hidden features.
    """
    out = net.forward_deals(batch.tokens, batch.points, batch.state, batch.mask)
    value = critic(torch.cat([batch.state, batch.critic_extra], dim=-1))
    return out, value


def _advantages(batch: Minibatch, cfg_ppo: dict):
    advantage = batch.advantage[batch.valid]
    if cfg_ppo["normalise_advantage"]:
        advantage = (advantage - advantage.mean()) / (advantage.std(unbiased=False) + 1e-8)
    return advantage


# The loss terms and the sign and config weight with which each enters the total.
TERMS = {
    "policy": (1.0, None),
    "critic": (1.0, "critic_weight"),
    "value_head": (1.0, "value_head_weight"),
    "q": (1.0, "q_weight"),
    "partner": (1.0, "partner_weight"),
    "cards": (1.0, "card_location_weight"),
    "entropy": (-1.0, "entropy_weight"),
}


def phase_of(state):
    """The index into C.PHASES of each state row (block B1)."""
    start, width = C.PHASE_BLOCK
    return state[..., start : start + width].argmax(dim=-1)


def compute_losses(
    out: Outputs, value, batch: Minibatch, cfg_ppo: dict, entropy_weights=None, guided: GuidedLoss | None = None
) -> dict:
    """Every loss term and the weighted total, over the valid decisions of the minibatch.

    out.logits are the masked logits of the heads: illegal actions hold -inf, so
    they have probability 0 here as they had when the action was taken.
    entropy_weights: None, or one entropy weight per phase (the entropy controller).
    Each decision's entropy then counts with the weight of its phase instead of
    `entropy_weight`. Nothing else changes.
    guided: None, or how the guided contract's bid is learnt (spec 039, part 5).
    Returns the terms by name, "total", "weighted" (each term as it enters the
    total), "logp" (the log-probability of the actions taken, under these weights) and
    "guided" (the part of "policy" that the guided contract adds; a monitor, not a term).
    """
    v = batch.valid
    action = batch.action[v][:, None]
    log_probs = F.log_softmax(out.logits[v], dim=-1)
    logp = log_probs.gather(1, action).squeeze(1)
    realised = batch.realised[v]
    form, delta = cfg_ppo["value_loss"], cfg_ppo["huber_delta"]
    entropy = policy_entropy(log_probs, batch.mask[v])

    usual = (
        batch.logp[v], _advantages(batch, cfg_ppo), cfg_ppo["clip_range"],
        None if batch.policy_weight is None else batch.policy_weight[v],
    )
    if guided is None:
        policy, guided_part = clipped_policy_loss(logp, *usual), logp.new_zeros(())
    else:
        policy, guided_part = guided_policy_loss(
            logp, log_probs, *usual, guided, batch.guided[v], batch.picked[v], batch.bid_logp[v]
        )
    terms = {
        "policy": policy,
        "entropy": entropy.mean(),
        "critic": value_error(value[v], batch.lambda_return[v], form, delta).sum(dim=-1).mean(),
        "value_head": value_error(out.value[v], realised, form, delta).sum(dim=-1).mean(),
        # The Q head learns the realised return of the action taken (D119 C).
        "q": value_error(out.q[v].gather(1, action).squeeze(1), realised.sum(dim=-1), form, delta).mean(),
        "partner": partner_loss(out.partner[v], batch.partner_target[v])[0],
        "cards": card_location_loss(out.cards[v], batch.card_target[v], batch.unseen[v])[0],
    }
    # Spec 038, criterion 9: the critic's loss on the difference part alone (a monitor, not a term).
    critic_difference = value_error(
        value[v][:, C.DIFFERENCE_PART], batch.lambda_return[v][:, C.DIFFERENCE_PART], form, delta
    ).mean()
    weighted = {
        name: sign * (1.0 if key is None else cfg_ppo[key]) * terms[name] for name, (sign, key) in TERMS.items()
    }
    if entropy_weights is not None:
        per_decision = entropy_weights.to(entropy)[phase_of(batch.state[v])]
        weighted["entropy"] = -(per_decision * entropy).mean()
    return {
        **terms,
        "total": sum(weighted.values()),
        "weighted": weighted,
        "logp": logp,
        "critic_difference": critic_difference,
        "guided": guided_part,
    }


# --------------------------------------------------------------------------
# The update
# --------------------------------------------------------------------------


def minibatches(order: np.ndarray, size: int) -> list:
    """Cut `order` into minibatches of `size`. A remainder under half a batch joins the one before.

    So no optimiser step is taken on a handful of seat-deals with normalised advantages.
    """
    chunks = [order[start : start + size] for start in range(0, len(order), size)]
    if len(chunks) > 1 and len(chunks[-1]) < size // 2:
        chunks[-2:] = [np.concatenate(chunks[-2:])]
    return chunks


def trunk_parameters(net) -> list:
    """The weights all heads share: everything of the actor but the heads."""
    return [weight for name, weight in net.named_parameters() if not name.startswith("heads.")]


def update(
    net, critic, optimizer, deals: SeatDeals, cfg_ppo: dict, device, rng: np.random.Generator, entropy_weights=None,
    guided: GuidedLoss | None = None,
) -> dict:
    """`epochs` passes over the seat-deals in minibatches of `update_batch`. Returns the mean losses.

    entropy_weights: None, or the entropy weight of each phase (see `compute_losses`).
    guided: None, or the rule of the guided contract. It adds two logs (spec 039, criterion 22):
    "loss/guided", and "guided/log_ratio_max", the largest rise of a guided action's
    log-probability over its stored value in any minibatch: the logarithm of the largest ratio.

    Actor and critic are clipped apart, each to `gradient_clip`, so a large
    critic gradient cannot shrink the actor's step. (The value, Q and auxiliary
    heads share the actor's trunk and its clip with the policy; "grad/trunk_..."
    shows how much each term pulls on the trunk.) The statistics stay on the
    device until the end: reading a number back makes the GPU wait.

    Measured on the first minibatch, before any step of this update:
    - "ppo/behaviour_mismatch": the largest difference between the stored
      log-probability of an action and the one these weights give. It is 0 when
      the update sees what the actor saw. Anything else is a pipeline bug.
    - "grad/trunk_<term>": the gradient norm of each loss term on the trunk.
    """
    net.train()
    critic.train()
    names = ("total", *TERMS, "critic_difference", *(() if guided is None else ("guided",)))
    sums = torch.zeros(len(names) + 2, device=device)  # the loss parts, then KL and clipped decisions
    # Per phase: entropy sum and decisions; then the same over the decisions with two or more legal slots.
    phases = torch.zeros(4, len(C.PHASES), device=device)
    partner = torch.zeros(4, device=device)  # hits and decisions: all with a partner, then partner not public
    guess = torch.zeros(2, 3, device=device)  # partner head, card head: hits, hits of a uniform guess, cases
    if entropy_weights is not None:
        entropy_weights = entropy_weights.to(device)
    largest_step = torch.full((), -torch.inf, device=device)
    weight = 0
    limit = float(np.log1p(cfg_ppo["clip_range"]))
    first = {}
    for epoch in range(cfg_ppo["epochs"]):
        for index in minibatches(rng.permutation(len(deals)), cfg_ppo["update_batch"]):
            index = np.sort(index)
            batch = deals.to_torch(device, index)
            out, value = evaluate(net, critic, batch)
            losses = compute_losses(out, value, batch, cfg_ppo, entropy_weights, guided)
            difference = batch.logp[batch.valid] - losses["logp"].detach()
            if guided is not None:
                steps = torch.where(batch.guided[batch.valid], -difference, largest_step.new_full((), -torch.inf))
                largest_step = torch.maximum(largest_step, steps.max())
            if not first:
                first["ppo/behaviour_mismatch"] = difference.abs().max()
                trunk = trunk_parameters(net)
                for name in TERMS:
                    if name == "critic":  # the critic is its own network: nothing reaches the actor
                        continue
                    grads = torch.autograd.grad(losses["weighted"][name], trunk, retain_graph=True, allow_unused=True)
                    first[f"grad/trunk_{name}"] = torch.sqrt(sum((g**2).sum() for g in grads if g is not None))
            optimizer.zero_grad(set_to_none=True)
            losses["total"].backward()
            actor_norm = torch.nn.utils.clip_grad_norm_(net.parameters(), cfg_ppo["gradient_clip"])
            critic_norm = torch.nn.utils.clip_grad_norm_(critic.parameters(), cfg_ppo["gradient_clip"])
            optimizer.step()
            first.setdefault("grad/actor", actor_norm)  # before clipping
            first.setdefault("grad/critic", critic_norm)

            n = int(deals.valid[index].sum())
            weight += n
            with torch.no_grad():
                sums += torch.stack(
                    [losses[name].detach() * n for name in names]
                    + [difference.sum(), (difference.abs() > limit).sum()]
                )
                if epoch == 0:
                    _phase_and_partner_stats(out, batch, phases, partner, guess)

    sums = (sums / weight).tolist()
    phases = phases.tolist()
    partner = partner.tolist()
    guess = guess.tolist()
    stats = {f"loss/{name}": value for name, value in zip(names, sums) if name != "entropy"}
    entropy = sums[names.index("entropy")]
    if entropy_weights is None:
        stats["loss/entropy"] = -cfg_ppo["entropy_weight"] * entropy  # the entropy term of the total
    else:  # the term as it entered the total, with the weight of each decision's phase
        stats["loss/entropy"] = stats["loss/total"] - sum(
            sign * (1.0 if key is None else cfg_ppo[key]) * stats[f"loss/{name}"]
            for name, (sign, key) in TERMS.items()
            if name != "entropy"
        )
    stats["entropy/mean"] = entropy
    for i, name in enumerate(C.PHASES):
        if phases[1][i]:
            stats[f"entropy/{name}"] = phases[0][i] / phases[1][i]
            # A decision with one legal slot has entropy 0 whatever the policy is. The mean above
            # moves with the share of such decisions; the mean below does not.
            stats[f"forced_share/{name}"] = 1.0 - phases[3][i] / phases[1][i]
            if phases[3][i]:
                stats[f"entropy_choice/{name}"] = phases[2][i] / phases[3][i]
    stats["aux/partner_accuracy"] = partner[0] / max(partner[1], 1)
    stats["aux/partner_accuracy_hidden"] = partner[2] / max(partner[3], 1)
    # Spec 008, criterion 14: next to each accuracy, what a uniform guess over the places still possible gets.
    stats["aux/partner_guess"] = guess[0][1] / max(guess[0][2], 1)
    stats["aux/card_accuracy"] = guess[1][0] / max(guess[1][2], 1)
    stats["aux/card_guess"] = guess[1][1] / max(guess[1][2], 1)
    stats["ppo/approx_kl"] = sums[-2]
    stats["ppo/clip_fraction"] = sums[-1]
    if guided is not None and torch.isfinite(largest_step):  # no guided action in this update: no number
        stats["guided/log_ratio_max"] = float(largest_step)
    stats.update({name: float(value) for name, value in first.items()})
    return stats


def possible_places(state):
    """Where each card can still be, as far as the state features say: (n, 54, 4) bool.

    Entry 0 is "out of play" (the talon, the declarer's hidden discards), entries 1 to 3
    the other seats, as in the card-location target. Meant for unseen cards (block F4).
    A seat is possible unless block F2 says it cannot hold the card. "Out of play" is
    possible before the talon is turned up (bidding, contract choice, king call), and
    during the announcements and the play for a seat that is not the declarer if the
    card is a suit card below the king: only those can be hidden discards (a discarded
    tarok is shown, kings are never discarded). The declarer has seen the talon and its
    own discards. Holds for the contracts with a talon exchange (deal flow A).

    Barvni valat (spec 010, criterion 51) follows the exchange of the solo contract it was
    raised from, as above. Klop and the other contracts from berač up (spec 010): the talon is never shown as a whole,
    so "out of play" is possible for every unseen card, the declarer's too. In klop the
    talon cards given to tricks are seen and are not unseen.
    """
    n = state.shape[0]
    start, width = C.CANNOT_HOLD_BLOCK
    seats = state[:, start : start + width].reshape(n, 3, C.N_CARDS) < 0.5
    phase = phase_of(state)
    talon_hidden = phase < C.PHASES.index("talon pick")
    contract_start, _ = C.CONTRACT_BLOCK
    contract = state[:, contract_start : contract_start + len(C.BIDS)] > 0.5
    # Barvni valat is raised from solo tri, dve or ena after their exchange (spec 010, criterion 51).
    high = contract[:, C.BIDS.index("berac") :].any(dim=1) & ~contract[:, C.BIDS.index("barvni valat")]
    no_exchange = contract[:, C.BIDS.index("klop")] | high
    talon_hidden = talon_hidden | no_exchange
    after_exchange = phase > C.PHASES.index("discard")
    declarer = state[:, C.ROLE_BLOCK[0] + C.ROLES.index("declarer")] > 0.5
    may_be_discarded = torch.ones(C.N_CARDS, dtype=torch.bool, device=state.device)
    may_be_discarded[: C.N_TAROKS] = False
    may_be_discarded[list(C.KINGS)] = False
    out = talon_hidden[:, None] | ((after_exchange & ~declarer)[:, None] & may_be_discarded[None, :])
    return torch.cat([out[:, :, None], seats.permute(0, 2, 1)], dim=2)


def possible_partners(state):
    """Which relative seat can still be the acting seat's one team-mate: (n, 4) bool, entry 0 never.

    The called partner knows the declarer. An opponent knows it is not the declarer.
    Once the declarer's partner is public (block B6), the declarer has that seat and an
    opponent the one seat left. Before the teams are fixed all three stay possible (the
    partner target is "none" there and such decisions are not counted).
    """

    def block(name):
        start, width = C.STATE_BLOCKS[name]
        return state[:, start : start + width] > 0.5

    declarer_seat, role, public = block("B3"), block("B4"), block("B6")
    is_declarer, is_partner, is_opponent = (
        role[:, C.ROLES.index(name)] for name in ("declarer", "called partner", "opponent")
    )
    out = torch.ones_like(declarer_seat)
    out[:, 0] = False
    known = public.any(dim=1)
    out = torch.where((is_declarer & known)[:, None], public, out)
    out = torch.where(is_partner[:, None], declarer_seat, out)
    out = torch.where(is_opponent[:, None], out & ~declarer_seat & ~public, out)
    out[:, 0] = False
    return out


def accuracy_and_guess(hit, counted, n_places):
    """Sums for an accuracy next to its guessing level: hits, expected hits of a uniform guess, cases.

    hit: the head was right. counted: the case counts. n_places: how many places were
    still possible there. A uniform guess over them is right with probability 1 / n_places.
    """
    counted = counted.float()
    return torch.stack(
        [(hit.float() * counted).sum(), (counted / n_places.float().clamp(min=1)).sum(), counted.sum()]
    )


def _phase_and_partner_stats(out, batch, phases, partner, guess) -> None:
    """Add this minibatch to the running sums (tensors on the device)."""
    v = batch.valid
    state = batch.state[v]
    entropy = policy_entropy(F.log_softmax(out.logits[v], dim=-1), batch.mask[v])
    phase = phase_of(state)
    choice = (batch.mask[v].sum(dim=1) > 1).to(entropy)
    phases[0].index_add_(0, phase, entropy)
    phases[1].index_add_(0, phase, torch.ones_like(entropy))
    phases[2].index_add_(0, phase, entropy * choice)
    phases[3].index_add_(0, phase, choice)
    target = batch.partner_target[v]
    has_partner = target != C.PARTNER_NONE
    # "None" is never a prediction: the guess is the best of the three other seats.
    best = out.partner[v][:, 1:].argmax(dim=1) + 1
    hit = (best == target) & has_partner
    start, width = C.REVEALED_PARTNER_BLOCK
    hidden = has_partner & (state[:, start : start + width].sum(dim=1) == 0)
    partner += torch.stack([hit.sum(), has_partner.sum(), (hit & hidden).sum(), hidden.sum()])
    guess += aux_sums(out.partner[v], out.cards[v], state, target, batch.card_target[v], batch.unseen[v])


def aux_sums(partner_logits, card_logits, state, partner_target, card_target, unseen):
    """For the partner head (row 0) and the card-location head (row 1): hits, hits of a uniform guess, cases.

    n decisions: partner_logits (n, 4), card_logits (n, 54, 4), state (n, 1382), partner_target (n,),
    card_target (n, 54), unseen (n, 54) bool. A decision without a partner and a card that
    is not unseen do not count. The uniform guess is over the places the state leaves
    possible (`possible_partners`, `possible_places`).
    """
    has_partner = partner_target != C.PARTNER_NONE
    best = partner_logits[:, 1:].argmax(dim=1) + 1
    partner = accuracy_and_guess((best == partner_target) & has_partner, has_partner, possible_partners(state).sum(dim=1))
    cards = accuracy_and_guess(card_logits.argmax(dim=-1) == card_target, unseen, possible_places(state).sum(dim=2))
    return torch.stack([partner, cards])


def rollout_stats(deals: SeatDeals, updates_done: int) -> dict:
    """Numbers about the collected data, before the update. `updates_done`: updates before this one."""
    v = deals.valid
    age = updates_done - deals.version[v]
    stats = {
        # In the real game the rewards of a deal add up to zero, so their mean says nothing.
        "reward/mean_abs": float(np.abs(deals.reward).mean()),
        "reward/std": float(deals.reward.std()),
        "rollout/seat_deals": float(len(deals)),
        "rollout/decisions": float(deals.decisions),
        # Updates between taking an action and training on it. 0: all data is from the current weights.
        "rollout/decision_age_max": float(age.max()),
        "rollout/decision_age_mean": float(age.mean()),
    }
    stats.update(shaping_stats(deals))  # spec 038: all 0 without shaping
    # Spec 008, criterion 12: the length of a seat-deal in decisions and in tokens (at its last decision).
    lengths = v.sum(axis=1)
    tokens = deals.points.max(axis=1)
    stats["rollout/decisions_per_seat_deal_mean"] = float(lengths.mean())
    stats["rollout/decisions_per_seat_deal_max"] = float(lengths.max())
    stats["rollout/tokens_per_seat_deal_mean"] = float(tokens.mean())
    stats["rollout/tokens_per_seat_deal_max"] = float(tokens.max())
    # Explained variance of the critic: its value when acting against the realised return.
    predicted = deals.value.sum(axis=-1)[v]
    realised = deals.realised.sum(axis=-1)[v]
    variance = realised.var()
    stats["critic/explained_variance"] = float(1.0 - (realised - predicted).var() / variance) if variance > 0 else 0.0
    actions = deals.action[v]
    for name, (first, count) in C.ACTION_GROUPS.items():
        share = float(((actions >= first) & (actions < first + count)).mean())
        if share > 0:
            stats[f"actions/{name}"] = share
    return stats


def _deal_keys(deals: SeatDeals) -> np.ndarray:
    """One number per seat-deal that is equal for the seats of one deal of one table."""
    return deals.table.astype(np.int64) * (int(deals.deal.max()) + 1) + deals.deal


def deal_stats(deals: SeatDeals) -> dict:
    """Monitors of the deals in a batch of real seat-deals (spec 008, criterion 13; D107).

    Read from the state features of each seat-deal's last decision, its first tokens and
    its score parts, once per deal (a deal has up to four stored seat-deals):
    - "deals/contract_<name>": the share of each contract played. The six normal contracts
      are always listed; another contract only when it occurs.
    - "deals/forehand_forced": the three other seats passed before forehand spoke, so
      forehand had to name a contract. "deals/forehand_forced_tri": it named tri (tri can
      only be played that way).
    - "reward/deal_sum_abs_max": the largest sum of a deal's four rewards (criterion 4: zero).
    - "deals/declarer_wins": the declarer's side won the game: its game part is positive,
      or its valat part where a valat replaces the game.
    - "deals/radelci_given": radelci given per deal: four after klop, a contract from berač
      up or any valat (spec 010, criteria 26 and 61; D164), else none.
    - "deals/radelci_held": the radelci the four seats hold at the start of the deal, from G3
      (a count above 3 reads as 3).
    - the monitors of the round of announcements and the reward size (`round_stats`, spec 018).

    Not meaningful on the mock, whose state features are noise.
    """
    _, first = np.unique(_deal_keys(deals), return_index=True)
    last = deals.valid[first].sum(axis=1) - 1
    state = deals.state[first, last]

    def entry(block):
        start, width = block
        return state[:, start : start + width]

    n = len(first)
    stats = {"deals/count": float(n)}
    contract = entry(C.CONTRACT_BLOCK).argmax(axis=1)
    counts = np.bincount(contract, minlength=len(C.BIDS))
    for index, name in enumerate(C.BIDS):
        if name in C.NORMAL_CONTRACTS or counts[index]:
            stats[f"deals/contract_{name.replace(' ', '_')}"] = float(counts[index] / n)
    # Tokens: the start token, then the calls of the auction. A pass is the first bid event.
    calls = deals.tokens[first, 1:4, 0]
    stats["deals/forehand_forced"] = float((calls == C.EVENT_GROUPS["BID"][0]).all(axis=1).mean())
    stats["deals/forehand_forced_tri"] = float((contract == C.BIDS.index("tri")).mean())
    # The true parts: under the planted fault of a control run `deals.parts` belong to another seat.
    won = deals.true_parts[first][:, [C.SCORE_PARTS.index("game"), C.SCORE_PARTS.index("valat")]].sum(axis=1)
    opponent = entry(C.ROLE_BLOCK)[:, C.ROLES.index("opponent")] > 0.5
    # Klop has no declarer (spec 010): its deals are left out of the share.
    declared = contract != C.BIDS.index("klop")
    won_by_side = np.where(opponent, -won, won) > 0
    wins = won_by_side[declared]
    stats["deals/declarer_wins"] = float(wins.mean()) if declared.any() else 0.0
    # Spec 012, criterion 16: the share of bidding decisions with a choice that pass (the first bid
    # slot), over every stored decision, not once per deal.
    phase_start, phase_width = C.STATE_BLOCKS["B1"]
    phase = deals.state[..., phase_start : phase_start + phase_width].argmax(axis=-1)
    bidding = deals.valid & (phase == C.PHASES.index("bidding")) & (deals.mask.sum(axis=-1) >= 2)
    if bidding.any():
        stats["bids/pass_share"] = float((deals.action[bidding] == C.ACTION_GROUPS["BID"][0]).mean())
    # Spec 012, criterion 16: the same share per contract, for each contract that occurs (not klop).
    for index, name in enumerate(C.BIDS):
        if counts[index] and name != "klop":
            stats[f"deals/declarer_wins_{name.replace(' ', '_')}"] = float(won_by_side[contract == index].mean())
    # Spec 010, criterion 61: the radelci per deal.
    valat_scored = deals.true_parts[first][:, C.SCORE_PARTS.index("valat")] != 0  # zero-sum: every seat has one
    gives = (contract == C.BIDS.index("klop")) | (contract >= C.BIDS.index("berac")) | valat_scored
    stats["deals/radelci_given"] = float(4 * gives.mean())
    stats["deals/radelci_held"] = float(3 * entry(C.STATE_BLOCKS["G3"]).sum(axis=1).mean())
    # Criterion 4: the largest sum of a deal's four rewards, over the deals stored for all four seats.
    _, inverse, counts = np.unique(_deal_keys(deals), return_inverse=True, return_counts=True)
    sums = np.zeros(len(counts))
    np.add.at(sums, inverse.reshape(-1), deals.true_parts.sum(axis=1, dtype=np.float64))
    stats["reward/deal_sum_abs_max"] = float(np.abs(sums[counts == 4]).max(initial=0.0))
    stats.update(round_stats(deals))
    return stats


# The round of announcements (deal flow B): the token ids it writes (docs/encoding.md, sections 3 and 4b).
ANNOUNCED = ("trula", "kralji", "kralj_ultimo", "pagat_ultimo", "valat")  # the order of the ANNOUNCE ids
GAME_LEVELS = ("none", "kontra", "re", "sub", "mort")  # the level of a target after 0 to 4 kontra tokens


def round_stats(deals: SeatDeals) -> dict:
    """Monitors of the round of announcements and of the size of the rewards (spec 018, criteria 1 to 5).

    Read from the tokens 146 to 156 of each seat-deal, up to its last visible token. The round
    is public, so every seat of a deal has the same such tokens; a deal is counted once
    (criterion 5), from its first stored seat-deal.
    - "round/announced_<bonus>": the share of deals in which the bonus was announced.
    - "round/game_<level>": the share of deals with the game at that level at the end of the
      round. Each KONTRA token on the game raises the level by one, so the number of such
      tokens is the level the last one left. The five shares add up to 1.
    - "round/bonus_kontra": the share of deals with a kontra on any of the five bonuses.
    Over the trained seat-deals (each one counts, not once per deal):
    - "reward/abs_mean", "reward/abs_max", "reward/share_above_10": the size of the rewards.
    - "round/decision_share": the share of the trained decisions in the phase "announcements".
    - "round/decisions_per_seat_deal": such decisions per trained seat-deal.
    """
    _, first = np.unique(_deal_keys(deals), return_index=True)
    events = deals.tokens[first, :, 0].astype(np.int64)
    seen = deals.points[first].max(axis=1)
    events = np.where(np.arange(events.shape[1])[None, :] < seen[:, None], events, C.EVENT_GROUPS["PAD"][0])
    n = len(first)
    stats = {}
    announce, _ = C.EVENT_GROUPS["ANNOUNCE"]
    for index, name in enumerate(ANNOUNCED):
        stats[f"round/announced_{name}"] = float((events == announce + index).any(axis=1).mean())
    kontra, count = C.EVENT_GROUPS["KONTRA"]
    level = (events == kontra).sum(axis=1)
    if level.max(initial=0) >= len(GAME_LEVELS):
        raise ValueError(f"a deal holds {int(level.max())} kontra tokens on the game; mort, the highest level, is 4")
    for index, name in enumerate(GAME_LEVELS):
        stats[f"round/game_{name}"] = float((level == index).sum() / n)
    stats["round/bonus_kontra"] = float(((events > kontra) & (events < kontra + count)).any(axis=1).mean())

    size = np.abs(deals.reward.astype(np.float64))
    stats["reward/abs_mean"] = float(size.mean())
    stats["reward/abs_max"] = float(size.max())
    stats["reward/share_above_10"] = float((size > 10).mean())
    phase = deals.state[..., C.PHASE_BLOCK[0] : C.PHASE_BLOCK[0] + C.PHASE_BLOCK[1]].argmax(axis=-1)
    in_round = ((phase == C.PHASES.index("announcements")) & deals.valid).sum()
    stats["round/decision_share"] = float(in_round / deals.valid.sum())
    stats["round/decisions_per_seat_deal"] = float(in_round / len(deals))
    return stats


class EntropyController:
    """One entropy weight per phase, steered so that the phase's policy entropy stays near a target.

    After every update, for each phase that had decisions in it:

        error    = (target - entropy) / target, cut to [-1, 1]
        integral <- integral * exp(gain * error),         kept inside [min_weight, max_weight]
        weight    = integral * exp(proportional * error), kept inside [min_weight, max_weight]

    An entropy under the target raises the weight, one above it lowers the weight. The
    integral moves slowly and remembers the level the phase needs; the proportional part
    answers at once and fades as the entropy comes back, which keeps the loop from swinging.
    The controller changes nothing but these weights (spec 008, criterion 17). All of its
    settings come from the config's [entropy_control] table; every weight and integral
    starts at [ppo] entropy_weight. With `enabled = false` the weights never move and the
    update uses [ppo] entropy_weight as before.
    """

    def __init__(self, cfg_control: dict, start_weight: float):
        self.cfg = cfg_control
        self.enabled = cfg_control["enabled"]
        self.integral = np.full(len(C.PHASES), float(start_weight))
        self.weights = np.full(len(C.PHASES), float(start_weight))

    @staticmethod
    def next_weights(
        integral: float, entropy: float, target: float, gain: float, proportional: float, min_weight: float, max_weight: float
    ) -> tuple:
        """(the new integral, the new weight) of one phase."""
        error = min(max((target - entropy) / target, -1.0), 1.0)
        integral = min(max(integral * float(np.exp(gain * error)), min_weight), max_weight)
        weight = min(max(integral * float(np.exp(proportional * error)), min_weight), max_weight)
        return integral, weight

    def step(self, entropies: dict) -> None:
        """entropies: phase name -> mean policy entropy of the phase's decisions in the last update."""
        if not self.enabled:
            return
        cfg = self.cfg
        for name, entropy in entropies.items():
            index = C.PHASES.index(name)
            self.integral[index], self.weights[index] = self.next_weights(
                self.integral[index],
                entropy,
                cfg["targets"][name],
                cfg["gain"],
                cfg["proportional"],
                cfg["min_weight"],
                cfg["max_weight"],
            )

    def in_band(self, entropies: dict) -> dict:
        """phase name -> the entropy lies within target * (1 - band) and target * (1 + band)."""
        band = self.cfg["band"]
        return {
            name: bool(self.cfg["targets"][name] * (1 - band) <= entropy <= self.cfg["targets"][name] * (1 + band))
            for name, entropy in entropies.items()
        }

    def tensor(self, device):
        """The weights for `compute_losses`, or None when the controller is off."""
        if not self.enabled:
            return None
        return torch.tensor(self.weights, dtype=torch.float32, device=device)

    def state(self) -> dict:
        """What a checkpoint keeps."""
        return {"integral": self.integral.tolist(), "weights": self.weights.tolist()}

    def load_state(self, state: dict) -> None:
        self.integral = np.array(state["integral"], dtype=np.float64)
        self.weights = np.array(state["weights"], dtype=np.float64)
