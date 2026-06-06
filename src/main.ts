import "./style.css";

const app = document.querySelector<HTMLDivElement>("#app")!;
app.innerHTML = `
  <div class="flex items-center justify-center h-screen bg-gray-50">
    <div class="text-center">
      <h1 class="text-xl font-bold text-gray-800 mb-2">NihongOCR</h1>
      <p class="text-sm text-gray-500">Capture a region to see the reading.</p>
    </div>
  </div>
`;
