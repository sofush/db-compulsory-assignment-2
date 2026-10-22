const m = db.getSiblingDB("mobility");

function search(cityId, fromStopId, toStopId, start, end) {
  if (toStopId === "") throw new Error("toStopId must not be empty");
  if (fromStopId === "") throw new Error("fromStopId must not be empty");
  if (end <= start)
    throw new Error("end datetime must be after or equal to start datetime");

  return m.journey_search
    .aggregate([
      { $unwind: "$departures" },
      {
        $match: {
          cityId: cityId,
          fromStopId: fromStopId,
          toStopId: toStopId,
          "departures.departureUtc": {
            $gte: start,
          },
          "departures.arrivalUtc": {
            $lt: end,
          },
          "departures.status": "Scheduled",
        },
      },
      {
        $set: {
          departure: "$departures",
        },
      },
      {
        $unset: "departures",
      },
      {
        $sort: {
          "departure.departureUtc": 1,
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
    ISODate("2026-10-02T18:00:00Z"),
    ISODate("2026-10-02T19:00:00Z"),
  ),
);

// [
//   {
//     _id: "LAB05:A",
//     cityId: "CPH",
//     routeId: "LINE-M2",
//     fromStopId: "STOP-NORREPORT",
//     toStopId: "STOP-AIRPORT",
//     serviceDate: "2026-10-02",
//     schemaVersion: 1,
//     price: Decimal128("36.00"),
//     currency: "DKK",
//     departure: {
//       tripId: "LAB05-T-OK",
//       departureUtc: ISODate("2026-10-02T06:20:00.000Z"),
//       arrivalUtc: ISODate("2026-10-02T06:40:00.000Z"),
//       availableSeats: 10,
//       status: "Scheduled",
//     },
//   },
// ];

// printjson(
//   search(
//     "CPH",
//     "STOP-NORREPORT",
//     "STOP-AIRPORT",
//     ISODate("2026-10-02T06:00:00Z"),
//     ISODate("2026-10-02T06:20:00Z"),
//   ),
// );

// []

// printjson(
//   search(
//     "CPH",
//     "STOP-NORREPORT",
//     "STOP-AIRPORT",
//     ISODate("2026-10-02T06:20:00Z"),
//     ISODate("2026-10-02T07:00:00Z"),
//   ),
// );

// [
//   {
//     _id: "LAB05:A",
//     cityId: "CPH",
//     routeId: "LINE-M2",
//     fromStopId: "STOP-NORREPORT",
//     toStopId: "STOP-AIRPORT",
//     serviceDate: "2026-10-02",
//     schemaVersion: 1,
//     price: Decimal128("36.00"),
//     currency: "DKK",
//     departure: {
//       tripId: "LAB05-T-OK",
//       departureUtc: ISODate("2026-10-02T06:20:00.000Z"),
//       arrivalUtc: ISODate("2026-10-02T06:40:00.000Z"),
//       availableSeats: 10,
//       status: "Scheduled",
//     },
//   },
// ];

// printjson(
//   search(
//     "CPH",
//     "STOP-AIRPORT",
//     "STOP-NORREPORT",
//     ISODate("2026-10-02T06:00:00Z"),
//     ISODate("2026-10-02T07:00:00Z"),
//   ),
// );

// [
//   {
//     _id: "LAB05:E",
//     cityId: "CPH",
//     routeId: "LINE-M2",
//     fromStopId: "STOP-AIRPORT",
//     toStopId: "STOP-NORREPORT",
//     serviceDate: "2026-10-02",
//     schemaVersion: 1,
//     price: Decimal128("36.00"),
//     currency: "DKK",
//     departure: {
//       tripId: "LAB05-T-E",
//       departureUtc: ISODate("2026-10-02T06:30:00.000Z"),
//       arrivalUtc: ISODate("2026-10-02T06:50:00.000Z"),
//       availableSeats: 10,
//       status: "Scheduled",
//     },
//   },
// ];

// printjson(
//   search(
//     "CPH",
//     "STOP-NORREPORT",
//     "STOP-AIRPORT",
//     ISODate("2026-10-03T06:00:00Z"),
//     ISODate("2026-10-03T07:00:00Z"),
//   ),
// );

// [
//   {
//     _id: "LAB05:F",
//     cityId: "CPH",
//     routeId: "LINE-M2",
//     fromStopId: "STOP-NORREPORT",
//     toStopId: "STOP-AIRPORT",
//     serviceDate: "2026-10-03",
//     schemaVersion: 1,
//     price: Decimal128("36.00"),
//     currency: "DKK",
//     departure: {
//       tripId: "LAB05-T-F",
//       departureUtc: ISODate("2026-10-03T06:20:00.000Z"),
//       arrivalUtc: ISODate("2026-10-03T06:40:00.000Z"),
//       availableSeats: 10,
//       status: "Scheduled",
//     },
//   },
// ];

// printjson(
//   search(
//     "CPH",
//     "STOP-NORREPORT",
//     "STOP-NO-MATCH",
//     ISODate("2026-10-02T06:00:00Z"),
//     ISODate("2026-10-02T07:00:00Z"),
//   ),
// );

// []
