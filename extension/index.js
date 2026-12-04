let port = browser.runtime.connectNative("download_source");

browser.downloads.onCreated.addListener((d) => {
  console.log(d);
  port.postMessage({
    type: "Start",
    id: d.id,
    site: d.referrer,
    download: d.url,
    path: d.filename,
  });
});

browser.downloads.onChanged.addListener((d) => {
  console.log(d);
  if (d.state.current === "complete")
    port.postMessage({ type: "Finish", id: d.id });
});

port.onMessage.addListener((response) => {
  console.log(`Received: ${response}`);
});

port.onDisconnect.addListener((x) => {
  console.log(x);
});
