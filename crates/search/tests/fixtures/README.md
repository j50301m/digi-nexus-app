# Search compatibility fixtures

`seed.json` contains six synthetic cards covering four languages, alternate art,
null attributes, dual colors and different card types.

`sdk_contract.json` and the [HTTP fixture](../../../api/src/fixtures/search-sdk-http.json)
record expected search settings, facets, errors and response fields. The
tests preserve language and art ordering and include empty, null and missing
fields. Service patch versions, task IDs and timings vary by run.

Run the ignored search integration tests against a disposable Meilisearch
instance. The fixture guards reject shared or production services.
