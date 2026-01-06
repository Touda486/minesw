import initWasm, { init_app, render, onclick, onstart, save_state } from "../wasm/pkg/minesw";

window.onload = async () => {
  await initWasm();
  init_app();

  const tickLoop = () => {
    render();
    requestAnimationFrame(tickLoop);
  };

  tickLoop();
};

const canvas = document.getElementById("canvas")!;
canvas.addEventListener("mousedown", (e) => {
  e.preventDefault();
  const rect = canvas.getBoundingClientRect();
  const x = e.clientX - rect.left;
  const y = e.clientY - rect.top;
  onclick(x, y, e.button);
});
canvas.addEventListener('contextmenu', (e) => { e.preventDefault(); });

document.getElementById("start")!.addEventListener("click", (e) => {
  e.preventDefault();
  e.stopPropagation();

  const widthInput = document.getElementById("width")! as HTMLInputElement;
  const heightInput = document.getElementById("height")! as HTMLInputElement;
  const bombInput = document.getElementById("bomb")! as HTMLInputElement;

  const width = Number(widthInput.value);
  const height = Number(heightInput.value);
  const bombs = Number(bombInput.value);

  onstart(width, height, bombs);
});

const save = () => { save_state(); };

window.addEventListener("pagehide", save);
document.addEventListener("visibilitychange", () => {
  if (document.visibilityState === "hidden") {
    save();
  }
});

