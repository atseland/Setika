// Kjøredelen av Setika-PCI-en (IMS PCI): viser Setika i en iframe med allow="cross-origin-isolated".
// T7-prøven (docs/tao.md). getState og getResponse er tomme til KR15.
define(["qtiCustomInteractionContext"], function (qtiCustomInteractionContext) {
  "use strict";
  qtiCustomInteractionContext.register({
    typeIdentifier: "setikaInteraction",
    getInstance: function (dom, config, state) {
      var url = (config.properties && config.properties.url) || "http://localhost:8701/app/";
      var frame = document.createElement("iframe");
      frame.src = url;
      frame.setAttribute("allow", "cross-origin-isolated");
      frame.setAttribute("title", "Setika");
      frame.className = "setika-iframe";
      frame.style.cssText = "border:0;width:100%;height:80vh;min-height:600px";
      var host = dom.querySelector(".setika-ramme") || dom;
      host.appendChild(frame);
      var instance = {
        getResponse: function () {
          return { base: { string: "" } };
        },
        getState: function () {
          return state || {};
        },
        oncompleted: function () {
          frame.remove();
        },
      };
      if (typeof config.onready === "function") config.onready(instance, instance.getState());
    },
  });
});
