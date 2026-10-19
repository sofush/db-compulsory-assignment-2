const m = db.getSiblingDB("mobility");

// Update status to Cancelled
printjson(
  m.journey_search.updateMany(
    {
      _id: /^LAB05:/,
      "departures.tripId": "LAB05-T-OK",
    },
    {
      $set: {
        "departures.$[trip].status": "Cancelled",
      },
    },
    {
      arrayFilters: [
        {
          "trip.tripId": "LAB05-T-OK",
        },
      ],
    },
  ),
);

// Update departureUtc and arrivalUtc
printjson(
  m.journey_search.updateMany(
    {
      _id: /^LAB05:/,
      "departures.tripId": "LAB05-T-OK",
    },
    {
      $set: {
        "departures.$[trip].departureUtc": ISODate("2026-10-02T07:05Z"),
        "departures.$[trip].arrivalUtc": ISODate("2026-10-02T07:25Z"),
      },
    },
    {
      arrayFilters: [
        {
          "trip.tripId": "LAB05-T-OK",
        },
      ],
    },
  ),
);

// Update price
printjson(
  m.journey_search.updateMany(
    {
      _id: /^LAB05:/,
      cityId: "CPH",
      routeId: "LINE-M2",
      price: new NumberDecimal("36.0"),
    },
    {
      $set: {
        price: new NumberDecimal("40.0"),
      },
    },
  ),
);
