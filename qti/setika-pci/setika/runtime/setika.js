// Kjøredelen av Setika-PCI-en (KR15, docs/tao.md). Bygger bare på IMS PCI-grensesnittet
// (qtiCustomInteractionContext.register, getInstance, getState, getResponse, oncompleted), ingen moduler fra en EPS.
// Setika vises i en iframe (`?tao=1`) og snakker med PCI-en over postMessage, bare med Setikas opprinnelse:
//   Setika -> PCI  {setika:"klar"}                       rammen er lastet og venter på tilstanden
//   PCI -> Setika  {setika:"start", tilstand}            tilstanden fra forrige gang (eller null)
//   Setika -> PCI  {setika:"tilstand", tilstand, nr}     etter hver endring
//   PCI -> Setika  {setika:"lagret", nr}                 plattformen har hentet tilstand nr (getState); fra 1 etter hvert «klar»
//   Setika -> PCI  {setika:"svar", svar:{data,mime,name}} besvarelsen (PDF) eleven leverte
//   Setika -> PCI  {setika:"utdatert"}                   dokumentet er endret etter at besvarelsen ble levert
// getResponse og getState er synkrone, så de svarer med det siste Setika sendte.
define(["qtiCustomInteractionContext"], function (qtiCustomInteractionContext) {
  "use strict";
  qtiCustomInteractionContext.register({
    typeIdentifier: "setikaInteraction",
    getInstance: function (dom, config, state) {
      var props = config.properties || {};
      var url = new URL(props.url || "https://cas.lektorseland.no/app/", location.href);
      url.searchParams.set("tao", "1");
      var origin = url.origin;
      var saved = state && typeof state === "object" ? state : {};
      var tilstand = typeof saved.tilstand === "string" ? saved.tilstand : null;
      var svar = saved.svar && typeof saved.svar.data === "string" ? saved.svar : null;
      // Nummeret på siste tilstand fra Setika, og det siste plattformen har hentet.
      var nr = 0;
      var hentet = 0;

      var frame = document.createElement("iframe");
      frame.src = url.href;
      // Isolering (delt minne for avbryt og input()) når siden rundt sender COOP og COEP.
      frame.setAttribute("allow", "cross-origin-isolated; clipboard-read; clipboard-write; fullscreen");
      frame.setAttribute("title", "Setika");
      frame.className = "setika-iframe";
      frame.style.cssText = "border:0;width:100%;height:80vh;min-height:600px";
      var host = dom.querySelector(".setika-ramme") || dom;
      host.appendChild(frame);

      function receive(event) {
        if (event.source !== frame.contentWindow || event.origin !== origin) return;
        var m = event.data;
        if (!m || typeof m.setika !== "string") return;
        if (m.setika === "klar") {
          // Rammen er lastet (på nytt): Setika nummererer fra 1 igjen, og kvitteringen følger med.
          nr = 0;
          hentet = 0;
          frame.contentWindow.postMessage({ setika: "start", tilstand: tilstand }, origin);
        } else if (m.setika === "tilstand" && typeof m.tilstand === "string") {
          tilstand = m.tilstand;
          if (typeof m.nr === "number") nr = m.nr;
        } else if (m.setika === "svar" && m.svar && typeof m.svar.data === "string") {
          // Ingen mellomrom i filnavnet: TAO (qtism) lagrer fil-svaret som "id : navn" og leser det med
          // sscanf("%s : %s"), så «Uten navn.pdf» blir «Uten», og neste steg i prøven feiler (docs/tao.md).
          var name = String(m.svar.name).replace(/\s+/g, "-");
          svar = { data: m.svar.data, mime: String(m.svar.mime), name: name };
        } else if (m.setika === "utdatert") {
          svar = null;
        }
      }
      window.addEventListener("message", receive);

      var instance = {
        getResponse: function () {
          return svar ? { base: { file: svar } } : { base: null };
        },
        getState: function () {
          // Setika advarer ved lukking til plattformen har hentet det siste (ui/src/web/tao.ts).
          if (nr > hentet && frame.contentWindow) {
            hentet = nr;
            frame.contentWindow.postMessage({ setika: "lagret", nr: nr }, origin);
          }
          return { tilstand: tilstand, svar: svar };
        },
        oncompleted: function () {
          window.removeEventListener("message", receive);
          frame.remove();
        },
      };
      if (typeof config.onready === "function") config.onready(instance, instance.getState());
    },
  });
});
