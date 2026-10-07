# Architecture

PacketGlass separates collection, aggregation, application control, rendering, and export. The Linux collector reads stable kernel text interfaces and sends immutable snapshots over an mpsc channel. The TUI never waits on collection. Aggregation derives rates and ordered host/protocol tables; exports serialize that current state without altering it.

The `capture::Capability` model is deliberately separate from collection. This makes it possible to add optional packet capture later without making launch dependent on privileges or native capture libraries.
