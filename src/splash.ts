import "./style.css";
import { listen } from "@tauri-apps/api/event";

const container = document.querySelector<HTMLDivElement>("#splash")!;

container.innerHTML = `
  <div class="flex flex-col items-center justify-center h-screen bg-gray-900 text-white select-none">
    <div class="text-2xl font-bold mb-4">NihongOCR</div>
    <div class="flex items-center space-x-2 text-sm text-gray-400">
      <div class="w-4 h-4 border-2 border-gray-400 border-t-white rounded-full animate-spin"></div>
      <span id="status">Loading OCR models...</span>
    </div>
  </div>
`;

const statusEl = document.getElementById("status")!;

listen("sidecar-message", (event) => {
  const payload = event.payload as { status?: string; type?: string };
  if (payload.status === "loading") {
    statusEl.textContent = "Loading OCR models...";
  } else if (payload.status === "ready") {
    statusEl.textContent = "Ready!";
  }
});
