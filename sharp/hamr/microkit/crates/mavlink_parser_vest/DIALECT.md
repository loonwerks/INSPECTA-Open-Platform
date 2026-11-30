# ArduPilotMega wire metadata

The firewall uses the bundled table in `src/dialect.rs` for message membership,
MAVLink 1 fixed payload length, MAVLink 2 maximum payload length, and CRC extra.
The table is generated from the full include closure of `ardupilotmega.xml`.

- MAVLink XML source: [mavlink/mavlink at c3c725aaabb0e10a363d432ade31a5b56ec7eb35](https://github.com/mavlink/mavlink/tree/c3c725aaabb0e10a363d432ade31a5b56ec7eb35/message_definitions/v1.0).
- Generator dependency: [pymavlink 2.4.50 at 1aa625b34ee7038b8a34671931ab9c55455197c0](https://github.com/ArduPilot/pymavlink/tree/1aa625b34ee7038b8a34671931ab9c55455197c0), the pinned XML repository's pymavlink submodule revision.
- Generation uses pymavlink `MAVXML` with `PROTOCOL_2_0`. The local script
  recursively follows includes, checks message ID uniqueness, and sorts by ID.
  The MAVLink 1 length excludes extension fields.

From this crate, with a directory containing the pinned `pymavlink/` checkout on
`PYTHONPATH`, run:

```sh
PYTHONPATH=/path/to/pymavlink-parent python3 tools/generate_dialect.py \
  /path/to/mavlink/message_definitions/v1.0 src/dialect.rs
```

The XML SHA-256 values printed by the generator are:

```text
8cff0bf2ae5bec60d16118bf37e1ec6e9f55f54aecc486df0b18f89977479047  ardupilotmega.xml
14b14aaac93f10b33deec31a71da7e45b3e17b9e2b805ef0d0e4f811028b7480  common.xml
0c08a5be4a858910ac02111a51551e0b8fa2088675a5ca0a48dfd7792fa94018  standard.xml
7b1e79a1cadedb618042a3f78c09a76ef1f7440df71fa179e647001eeab7475b  minimal.xml
bd9adf101205744270be9b5fc7205d1c73e365a619435fffc2623958069da516  uAvionix.xml
e40ec11a6d76b48eb815c101c96b1849c76a8ba5302a01d39f1941ff9c501bbb  icarous.xml
31f20f01d436f2fbaaaf86f4a51c60cc01bc42722ae4c5ad403afeaaaa512deb  loweheiser.xml
b4f76d660b41b16746f67fa8e17321ea6b65448791045154105f29b3a70ce7b9  cubepilot.xml
f5b5ba62d0b65953438981ca95fc45dceb98d63601dfc0705ad91184227ee24d  csAirLink.xml
```

The 326-entry generated table has SHA-256
`ff1cba22a054165740f371a2402c7c5d9918e17fd62f02e9bc23ac15ce011bf8`.
Regenerating with these inputs produced a byte-for-byte match.
