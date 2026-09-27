import { defineConfig } from 'vitest/config';

export default defineConfig({
  // Relative asset paths let the build be served from any sub-path, such as a
  // GitHub Pages project site, without knowing the repository name up front.
  base: './',
  build: {
    target: 'es2022',
  },
  test: {
    environment: 'jsdom',
    include: ['tests/**/*.test.ts'],
    coverage: {
      provider: 'v8',
      include: ['src/**/*.ts'],
      exclude: ['src/main.ts', 'src/**/*.d.ts'],
      thresholds: {
        lines: 90,
        functions: 90,
        branches: 85,
        statements: 90,
      },
    },
  },
});
