const m = db.getSiblingDB("mobility");

const incorrectQuery = {
  cityId: "CPH",
  fromStopId: "STOP-NORREPORT",
  toStopId: "STOP-AIRPORT",
  "departures.status": "Scheduled",
  "departures.departureUtc": { $gte: ISODate("2026-10-02T06:00Z") },
};

printjson(m.journey_search.find(incorrectQuery).toArray());

// [
//   {
//     _id: 'LAB05:A',
//     cityId: 'CPH',
//     routeId: 'LINE-M2',
//     fromStopId: 'STOP-NORREPORT',
//     toStopId: 'STOP-AIRPORT',
//     serviceDate: '2026-10-02',
//     schemaVersion: 1,
//     price: Decimal128('36.00'),
//     currency: 'DKK',
//     departures: [
//       {
//         tripId: 'LAB05-T-EARLY',
//         departureUtc: ISODate('2026-10-02T05:50:00.000Z'),
//         arrivalUtc: ISODate('2026-10-02T06:10:00.000Z'),
//         availableSeats: 10,
//         status: 'Scheduled'
//       },
//       {
//         tripId: 'LAB05-T-CANCEL',
//         departureUtc: ISODate('2026-10-02T06:10:00.000Z'),
//         arrivalUtc: ISODate('2026-10-02T06:30:00.000Z'),
//         availableSeats: 10,
//         status: 'Cancelled'
//       },
//       {
//         tripId: 'LAB05-T-OK',
//         departureUtc: ISODate('2026-10-02T06:20:00.000Z'),
//         arrivalUtc: ISODate('2026-10-02T06:40:00.000Z'),
//         availableSeats: 10,
//         status: 'Scheduled'
//       },
//       {
//         tripId: 'LAB05-T-EDGE',
//         departureUtc: ISODate('2026-10-02T07:00:00.000Z'),
//         arrivalUtc: ISODate('2026-10-02T07:20:00.000Z'),
//         availableSeats: 10,
//         status: 'Scheduled'
//       }
//     ]
//   },
//   {
//     _id: 'LAB05:B',
//     cityId: 'CPH',
//     routeId: 'LAB-OTHER-ROUTE',
//     fromStopId: 'STOP-NORREPORT',
//     toStopId: 'STOP-AIRPORT',
//     serviceDate: '2026-10-02',
//     schemaVersion: 1,
//     price: Decimal128('36.00'),
//     currency: 'DKK',
//     departures: [
//       {
//         tripId: 'LAB05-T-B1',
//         departureUtc: ISODate('2026-10-02T05:55:00.000Z'),
//         arrivalUtc: ISODate('2026-10-02T06:15:00.000Z'),
//         availableSeats: 10,
//         status: 'Scheduled'
//       },
//       {
//         tripId: 'LAB05-T-B2',
//         departureUtc: ISODate('2026-10-02T06:15:00.000Z'),
//         arrivalUtc: ISODate('2026-10-02T06:35:00.000Z'),
//         availableSeats: 10,
//         status: 'Cancelled'
//       }
//     ]
//   },
//   {
//     _id: 'LAB05:F',
//     cityId: 'CPH',
//     routeId: 'LINE-M2',
//     fromStopId: 'STOP-NORREPORT',
//     toStopId: 'STOP-AIRPORT',
//     serviceDate: '2026-10-03',
//     schemaVersion: 1,
//     price: Decimal128('36.00'),
//     currency: 'DKK',
//     departures: [
//       {
//         tripId: 'LAB05-T-F',
//         departureUtc: ISODate('2026-10-03T06:20:00.000Z'),
//         arrivalUtc: ISODate('2026-10-03T06:40:00.000Z'),
//         availableSeats: 10,
//         status: 'Scheduled'
//       }
//     ]
//   }
// ]

// Forklaring: incorrectQuery herover matcher enten 'status' eller 'departureUtc'.
// Den matcher ikke nødvendigvis begge værdier indenfor det samme objekt i listen,
// det gør $elemMatch derimod.

const correctQuery = {
  cityId: "CPH",
  fromStopId: "STOP-NORREPORT",
  toStopId: "STOP-AIRPORT",
  departures: {
    $elemMatch: {
      status: "Scheduled",
      departureUtc: { $gte: ISODate("2026-10-02T06:00Z") },
    },
  },
};

printjson(m.journey_search.find(correctQuery).toArray());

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
//     departures: [
//       {
//         tripId: "LAB05-T-EARLY",
//         departureUtc: ISODate("2026-10-02T05:50:00.000Z"),
//         arrivalUtc: ISODate("2026-10-02T06:10:00.000Z"),
//         availableSeats: 10,
//         status: "Scheduled",
//       },
//       {
//         tripId: "LAB05-T-CANCEL",
//         departureUtc: ISODate("2026-10-02T06:10:00.000Z"),
//         arrivalUtc: ISODate("2026-10-02T06:30:00.000Z"),
//         availableSeats: 10,
//         status: "Cancelled",
//       },
//       {
//         tripId: "LAB05-T-OK",
//         departureUtc: ISODate("2026-10-02T06:20:00.000Z"),
//         arrivalUtc: ISODate("2026-10-02T06:40:00.000Z"),
//         availableSeats: 10,
//         status: "Scheduled",
//       },
//       {
//         tripId: "LAB05-T-EDGE",
//         departureUtc: ISODate("2026-10-02T07:00:00.000Z"),
//         arrivalUtc: ISODate("2026-10-02T07:20:00.000Z"),
//         availableSeats: 10,
//         status: "Scheduled",
//       },
//     ],
//   },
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
//     departures: [
//       {
//         tripId: "LAB05-T-F",
//         departureUtc: ISODate("2026-10-03T06:20:00.000Z"),
//         arrivalUtc: ISODate("2026-10-03T06:40:00.000Z"),
//         availableSeats: 10,
//         status: "Scheduled",
//       },
//     ],
//   },
// ];
