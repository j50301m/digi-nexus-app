import { defineConfig, type Plugin } from "vite";
import react from "@vitejs/plugin-react";
import tailwindcss from "@tailwindcss/vite";

function buildInputs(): Plugin {
  let apiOrigin = "http://localhost:8080";
  return {
    name: "public-build-inputs",
    configResolved(config) { apiOrigin = config.env.VITE_API_URL ?? apiOrigin; },
    generateBundle() {
      this.emitFile({ type: "asset", fileName: "build-inputs.json", source: JSON.stringify({ api_origin: apiOrigin }) });
    },
  };
}

export default defineConfig({
  plugins: [react(), tailwindcss(), buildInputs()],
  server: { port: 5173 },
});
