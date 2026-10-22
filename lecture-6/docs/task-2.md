# step 1
SET search:LAB06:CPH:STOP-NORREPORT:STOP-AIRPORT "[
  {
    _id: 'LAB05:A',
    cityId: 'CPH',
    routeId: 'LINE-M2',
    fromStopId: 'STOP-NORREPORT',
    toStopId: 'STOP-AIRPORT',
    serviceDate: '2026-10-02',
    schemaVersion: 1,
    price: Decimal128('36.00'),
    currency: 'DKK',
    departure: {
      tripId: 'LAB05-T-OK',
      departureUtc: ISODate('2026-10-02T06:20:00.000Z'),
      arrivalUtc: ISODate('2026-10-02T06:40:00.000Z'),
      availableSeats: 10,
      status: 'Scheduled'
    }
  }
]" EX 300

# step 2
```bash
$ task file --silent -- search.js
[]
```

# step 3
```redis
127.0.0.1:6379> GET search:LAB06:CPH:STOP-NORREPORT:STOP-AIRPORT
"[  {    _id: 'LAB05:A',    cityId: 'CPH',    routeId: 'LINE-M2',    fromStopId: 'STOP-NORREPORT',    toStopId: 'STOP-AIRPORT',    serviceDate: '2026-10-02',    schemaVersion: 1,    price: Decimal128('36.00'),    currency: 'DKK',    departure: {      tripId: 'LAB05-T-OK',      departureUtc: ISODate('2026-10-02T06:20:00.000Z'),      arrivalUtc: ISODate('2026-10-02T06:40:00.000Z'),      availableSeats: 10,      status: 'Scheduled'    }  }]"

127.0.0.1:6379> TTL search:LAB06:CPH:STOP-NORREPORT:STOP-AIRPORT
(integer) 286
```

# step 4
Nøglen: search:LAB06:CPH:STOP-NORREPORT:STOP-AIRPORT
Cachet værdi: "[  {    _id: 'LAB05:A',    cityId: 'CPH',    routeId: 'LINE-M2',    fromStopId: 'STOP-NORREPORT',    toStopId: 'STOP-AIRPORT',    serviceDate: '2026-10-02',    schemaVersion: 1,    price: Decimal128('36.00'),    currency: 'DKK',    departure: {      tripId: 'LAB05-T-OK',      departureUtc: ISODate('2026-10-02T06:20:00.000Z'),      arrivalUtc: ISODate('2026-10-02T06:40:00.000Z'),      availableSeats: 10,      status: 'Scheduled'    }  }]"
Aften søgning: "[]"
