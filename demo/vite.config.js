import { defineConfig } from "vite";

// override with BASE_URL for a local or differently rooted deployment.
export default defineConfig({
  base: process.env.BASE_URL ?? "/PerfectLingua/",
  build: {
    target: "es2022",
    sourcemap: true,
  },
  worker: {
    format: "es",
  },
});
