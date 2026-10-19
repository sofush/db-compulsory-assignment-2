const m = db.getSiblingDB("mobility");

// Change one field so the document becomes invalid.
// Then try m.journey_search.insertOne(invalid).

try {
  const invalid1 = m.journey_search.findOne({ _id: "LAB05:A" });

  invalid1._id = "LAB05:INVALID-1";
  invalid1.departures[0].departureUtc = "2026-10-02T06:20:00Z";
  m.journey_search.insertOne(invalid1);
} catch (e) {
  print(e.errmsg);
  print(e.errorResponse);
}

try {
  const invalid2 = m.journey_search.findOne({ _id: "LAB05:A" });

  invalid2._id = "LAB05:INVALID-2";
  invalid2.departures[0].availableSeats = -1;
  m.journey_search.insertOne(invalid2);
} catch (e) {
  print(e.errmsg);
  print(e.errorResponse);
}

/*
Document failed validation
{
  index: 0,
  code: 121,
  errmsg: 'Document failed validation',
  errInfo: {
    failingDocumentId: 'LAB05:INVALID-1',
    details: {
      operatorName: '$jsonSchema',
      schemaRulesNotSatisfied: [
        {
          operatorName: 'properties',
          propertiesNotSatisfied: [ { propertyName: 'departures', details: [Array] } ]
        }
      ]
    }
  }
}

Document failed validation
{
  index: 0,
  code: 121,
  errmsg: 'Document failed validation',
  errInfo: {
    failingDocumentId: 'LAB05:INVALID-2',
    details: {
      operatorName: '$jsonSchema',
      schemaRulesNotSatisfied: [
        {
          operatorName: 'properties',
          propertiesNotSatisfied: [ { propertyName: 'departures', details: [Array] } ]
        }
      ]
    }
  }
}
*/
