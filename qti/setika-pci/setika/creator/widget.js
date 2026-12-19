// Widgeten i forfatterverktøyet: TAOs widget for egne interaksjoner med tilstandene over.
define([
  "taoQtiItem/qtiCreator/widgets/interactions/customInteraction/Widget",
  "setikaInteraction/setika/creator/states",
], function (Widget, states) {
  "use strict";
  var SetikaWidget = Widget.clone();
  SetikaWidget.initCreator = function () {
    this.registerStates(states);
    Widget.initCreator.call(this);
    this.element.getResponseDeclaration().setTemplate("NONE");
  };
  return SetikaWidget;
});
