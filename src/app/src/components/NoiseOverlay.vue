<!-- The noise overlay (criterion 21): feTurbulence at 3% opacity, fixed, no pointer events. -->
<template>
  <svg class="noise" aria-hidden="true" xmlns="http://www.w3.org/2000/svg">
    <filter id="noise-filter">
      <feTurbulence type="fractalNoise" baseFrequency="0.85" numOctaves="3" stitchTiles="stitch" />
    </filter>
    <rect width="100%" height="100%" filter="url(#noise-filter)" />
  </svg>
</template>

<style scoped>
.noise {
  position: fixed;
  inset: 0;
  width: 100%;
  height: 100%;
  pointer-events: none;
  opacity: 0.03;
  z-index: 1000;
}
</style>
