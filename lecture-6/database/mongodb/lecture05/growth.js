const m = db.getSiblingDB("mobility");

const original = m.journey_search.findOne({
  _id: "LAB05:A",
});

const growth = {
  ...original,
  _id: "LAB05:GROWTH",
};

growth.departures = Array.from({ length: 100 }, (_, i) => ({
  ...original.departures[0],
  tripId: `LAB05-GROWTH-${i}`,
}));

m.journey_search.deleteOne({ _id: "LAB05:GROWTH" });

m.journey_search.insertOne(growth);

function get_size() {
  return m.journey_search
    .aggregate([
      {
        $match: {
          _id: "LAB05:GROWTH",
        },
      },
      {
        $project: {
          _id: 0,
          bytes: {
            $bsonSize: "$$ROOT",
          },
          departures: {
            $size: "$departures",
          },
        },
      },
    ])
    .toArray();
}

printjson(get_size());

// 100 departures:
// [
//   {
//     bytes: 12307,
//     departures: 100,
//   },
// ];

const departures = Array.from({ length: 1000 }, (_, i) => ({
  ...original.departures[0],
  tripId: `LAB05-GROWTH-${i}`,
}));

m.journey_search.updateOne({ _id: "LAB05:GROWTH" }, { $set: { departures } });

printjson(get_size());

// [
//   {
//     bytes: 123007,
//     departures: 1000,
//   },
// ];

// "Based on what you measured, decide how you would prevent this type
// of document from growing indefinitely":
//
// Jeg ville begrænse antallet af departures ved at slette
// forældede objekter, som ikke længere er relevante.
