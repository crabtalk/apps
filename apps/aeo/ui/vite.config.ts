import { svelte } from "@sveltejs/vite-plugin-svelte";
import { defineConfig } from "vite";
import { viteSingleFile } from "vite-plugin-singlefile";

export default defineConfig({
  plugins: [svelte(), viteSingleFile()],
  build: {
    rolldownOptions: { input: "report.html" },
    cssTarget: ["chrome123", "edge123", "firefox120", "safari17.5"],
  },
});
