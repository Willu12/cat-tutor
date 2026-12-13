(async () => {
  const address = chrome.runtime.getURL("pkg/cat_tutor.js");
  const mod = await import(address);

  const { default: init, run, process_event } = mod;
  await init();
  window.addEventListener("message", (event) => {
    if (event.source !== window || event.data?.source !== "cat-tutor") {
      return;
    }
    process_event(event.data.kind);

  }
  )
  await run(chrome.runtime.getURL("sprites/"));
})();

