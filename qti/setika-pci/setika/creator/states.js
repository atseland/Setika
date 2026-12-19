// Tilstandene i forfatterverktøyet: TAOs standardtilstander for egne interaksjoner, uten fasit og poengkart.
define([
  "taoQtiItem/qtiCreator/widgets/states/factory",
  "taoQtiItem/qtiCreator/widgets/interactions/customInteraction/states/states",
], function (factory, states) {
  "use strict";
  return factory.createBundle(states, arguments, ["correct", "map"]);
});
