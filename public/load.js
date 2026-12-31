window.addEventListener("error", (e) => {
  if (!e.message) return;
  const root = document.querySelector("#root");
  if (root && !root.children.length)
    root.textContent = "RiftZero · " + e.message;
  if (window.__TAURI_INTERNALS__)
    window.__TAURI_INTERNALS__.invoke("ui_error", {
      err: String(e.message).slice(0, 240),
    });
});
