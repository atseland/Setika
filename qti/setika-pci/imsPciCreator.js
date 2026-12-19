// Forfatterdelen av Setika-PCI-en (IMS PCI i TAO), uten egne skjemaer.
define([
  "setikaInteraction/setika/creator/widget",
  "tpl!setikaInteraction/setika/creator/markup",
], function (Widget, markupTpl) {
  "use strict";
  return {
    getTypeIdentifier: function () {
      return "setikaInteraction";
    },
    getWidget: function () {
      return Widget;
    },
    getDefaultProperties: function () {
      return { url: "http://localhost:8701/app/" };
    },
    afterCreate: function (pci) {
      pci.getResponseDeclaration().setTemplate("NONE");
    },
    getMarkupTemplate: function () {
      return markupTpl;
    },
    getMarkupData: function (pci, data) {
      return data;
    },
  };
});
