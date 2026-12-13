
(() => {
  const originalFetch = window.fetch;
  window.fetch = async function (...args) {
    const response = await originalFetch.apply(window, args);
    const url = typeof args[0] === "string" ? args[0] : args[0].url;

    if (url.includes("/check/")) {
      const response_copy = response.clone();
      response_copy.json().then(data => {
        const event = getEvent(data);
        if (event != null) {
          window.postMessage({ source: "cat-tutor", kind: getEvent(data) }, "*")
        }
      }
      ).catch(
        (err) => console.log("[cat-tutor]", err)
      )


    }

    return response;
  }

  function getEvent(data) {
    const state = data.state.toLowerCase();
    if (state === "pending") {
      return "pending";
    }

    if (state === "success") {
      if (data.status_msg.toLowerCase() === "accepted") {
        return "accepted";
      }
      return "failed";
    }
    return null;
  }
})();
