// ESLint for the app (spec 019, criterion 65): TypeScript and Vue rules.
import js from '@eslint/js'
import globals from 'globals'
import tseslint from 'typescript-eslint'
import vue from 'eslint-plugin-vue'

export default tseslint.config(
  { ignores: ['dist/**', 'dist-next/**', 'dev-dist/**', 'node_modules/**', 'engine-wasm/**', 'src/engine/pkg/**', 'test-results/**', 'playwright-report/**'] },
  js.configs.recommended,
  ...tseslint.configs.recommended,
  ...vue.configs['flat/recommended'],
  {
    files: ['**/*.vue'],
    languageOptions: { parserOptions: { parser: tseslint.parser } },
  },
  {
    languageOptions: { globals: { ...globals.browser, ...globals.node } },
    rules: {
      'vue/multi-word-component-names': 'off',
      'vue/max-attributes-per-line': 'off',
      'vue/singleline-html-element-content-newline': 'off',
      'vue/html-self-closing': 'off',
      // Criterion 24, a second net beside scripts/check-style.mjs.
      'vue/no-bare-strings-in-template': ['error', { allowlist: ['←', '→', '·', '×', '−', '+', '⋮'] }],
    },
  },
)
