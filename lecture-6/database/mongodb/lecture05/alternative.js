const m = db.getSiblingDB("mobility");

if (!m.getCollectionNames().includes("journey_search_by_trip")) {
  m.createCollection("journey_search_by_trip");
} else {
  m.journey_search_by_trip.deleteMany({
    $or: [{ _id: /^LAB05:/ }, { tripId: /^LAB05-/ }],
  });
}

const journeys = m.journey_search.find({ _id: /^LAB05:/ }).toArray();

for (const journey of journeys) {
  for (const departure of journey.departures) {
    const id = `${journey.cityId}:${journey.routeId}:${journey.fromStopId}:${journey.toStopId}:${departure.tripId}`;

    const obj = {
      _id: id,
      cityId: journey.cityId,
      routeId: journey.routeId,
      fromStopId: journey.fromStopId,
      toStopId: journey.toStopId,
      serviceDate: journey.serviceDate,
      price: journey.price,
      currency: journey.currency,
      tripId: departure.tripId,
      departureUtc: departure.departureUtc,
      arrivalUtc: departure.arrivalUtc,
      availableSeats: departure.availableSeats,
      status: departure.status,
    };

    m.journey_search_by_trip.insertOne(obj);
  }
}

function search(cityId, fromStopId, toStopId, start, end) {
  if (toStopId === "") throw new Error("toStopId must not be empty");
  if (fromStopId === "") throw new Error("fromStopId must not be empty");
  if (end <= start)
    throw new Error("end datetime must be after or equal to start datetime");

  return m.journey_search_by_trip
    .aggregate([
      {
        $match: {
          cityId: cityId,
          fromStopId: fromStopId,
          toStopId: toStopId,
          departureUtc: { $gte: start },
          arrivalUtc: { $lt: end },
          status: "Scheduled",
        },
      },
      {
        $sort: {
          departureUtc: 1,
        },
      },
    ])
    .toArray();
}

printjson(
  search(
    "CPH",
    "STOP-NORREPORT",
    "STOP-AIRPORT",
    ISODate("2026-10-02T06:00:00Z"),
    ISODate("2026-10-02T07:00:00Z"),
  ),
);

// [
//   {
//     _id: 'CPH:LINE-M2:STOP-NORREPORT:STOP-AIRPORT:LAB05-T-OK',
//     cityId: 'CPH',
//     routeId: 'LINE-M2',
//     fromStopId: 'STOP-NORREPORT',
//     toStopId: 'STOP-AIRPORT',
//     serviceDate: '2026-10-02',
//     price: Decimal128('36.00'),
//     currency: 'DKK',
//     tripId: 'LAB05-T-OK',
//     departureUtc: ISODate('2026-10-02T06:20:00.000Z'),
//     arrivalUtc: ISODate('2026-10-02T06:40:00.000Z'),
//     availableSeats: 10,
//     status: 'Scheduled'
//   }
// ]

printjson(
  search(
    "CPH",
    "STOP-NORREPORT",
    "STOP-AIRPORT",
    ISODate("2026-10-02T06:00:00Z"),
    ISODate("2026-10-02T06:20:00Z"),
  ),
);

// []

printjson(
  search(
    "CPH",
    "STOP-NORREPORT",
    "STOP-AIRPORT",
    ISODate("2026-10-02T06:20:00Z"),
    ISODate("2026-10-02T07:00:00Z"),
  ),
);

// [
//   {
//     _id: 'CPH:LINE-M2:STOP-NORREPORT:STOP-AIRPORT:LAB05-T-OK',
//     cityId: 'CPH',
//     routeId: 'LINE-M2',
//     fromStopId: 'STOP-NORREPORT',
//     toStopId: 'STOP-AIRPORT',
//     serviceDate: '2026-10-02',
//     price: Decimal128('36.00'),
//     currency: 'DKK',
//     tripId: 'LAB05-T-OK',
//     departureUtc: ISODate('2026-10-02T06:20:00.000Z'),
//     arrivalUtc: ISODate('2026-10-02T06:40:00.000Z'),
//     availableSeats: 10,
//     status: 'Scheduled'
//   }
// ]

printjson(
  search(
    "CPH",
    "STOP-AIRPORT",
    "STOP-NORREPORT",
    ISODate("2026-10-02T06:00:00Z"),
    ISODate("2026-10-02T07:00:00Z"),
  ),
);

// [
//   {
//     _id: 'CPH:LINE-M2:STOP-AIRPORT:STOP-NORREPORT:LAB05-T-E',
//     cityId: 'CPH',
//     routeId: 'LINE-M2',
//     fromStopId: 'STOP-AIRPORT',
//     toStopId: 'STOP-NORREPORT',
//     serviceDate: '2026-10-02',
//     price: Decimal128('36.00'),
//     currency: 'DKK',
//     tripId: 'LAB05-T-E',
//     departureUtc: ISODate('2026-10-02T06:30:00.000Z'),
//     arrivalUtc: ISODate('2026-10-02T06:50:00.000Z'),
//     availableSeats: 10,
//     status: 'Scheduled'
//   }
// ]

printjson(
  search(
    "CPH",
    "STOP-NORREPORT",
    "STOP-AIRPORT",
    ISODate("2026-10-03T06:00:00Z"),
    ISODate("2026-10-03T07:00:00Z"),
  ),
);

// [
//   {
//     _id: 'CPH:LINE-M2:STOP-NORREPORT:STOP-AIRPORT:LAB05-T-F',
//     cityId: 'CPH',
//     routeId: 'LINE-M2',
//     fromStopId: 'STOP-NORREPORT',
//     toStopId: 'STOP-AIRPORT',
//     serviceDate: '2026-10-03',
//     price: Decimal128('36.00'),
//     currency: 'DKK',
//     tripId: 'LAB05-T-F',
//     departureUtc: ISODate('2026-10-03T06:20:00.000Z'),
//     arrivalUtc: ISODate('2026-10-03T06:40:00.000Z'),
//     availableSeats: 10,
//     status: 'Scheduled'
//   }
// ]

printjson(
  search(
    "CPH",
    "STOP-NORREPORT",
    "STOP-NO-MATCH",
    ISODate("2026-10-02T06:00:00Z"),
    ISODate("2026-10-02T07:00:00Z"),
  ),
);

// []

// Cancel LAB05-T-OK

m.journey_search_by_trip.updateMany(
  {
    tripId: "LAB05-T-OK",
  },
  {
    $set: {
      status: "Cancelled",
    },
  },
);
