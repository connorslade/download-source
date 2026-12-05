let port = browser.runtime.connectNative("download_source");

browser.downloads.onCreated.addListener((d) => {
  port.postMessage({
    type: "Start",
    id: d.id,
    site: d.referrer,
    download: d.url,
    path: d.filename,
  });
});

browser.downloads.onChanged.addListener((d) => {
  if (d.state.current === "complete")
    port.postMessage({ type: "Finish", id: d.id });
});

port.onMessage.addListener(console.log);
port.onDisconnect.addListener(console.log);
