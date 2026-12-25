# UiMap information catalog

For Retail and PTR, name, type, parent and flags of every map come from the
generated UiMap catalog. `SimState.maps` lists some map IDs and takes their
details from the same catalog. Wrath uses the same list without flags; the
Retail export does not establish its map catalog.

The catalog contains named rows from an enUS UiMap export. The contributor
reported build 12.1.0.69497. Independently, all 1,958 generated rows and their
names, types, parent IDs, and flags match a local 12.1.0.69933 export. This
comparison does not establish the claimed earlier build's provenance.

Map 946 is Cosmic, type 0, with parent 0. Map 947 is Azeroth, type 1, with
parent 946.
