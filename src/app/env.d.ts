/// <reference types="vite/client" />
/// <reference types="vite-plugin-pwa/client" />

/** The app version from package.json, set by vite.config.ts. */
declare const __APP_VERSION__: string

/** The engine version from src/engine/Cargo.toml, until the module reports its own. */
declare const __ENGINE_VERSION__: string
