# mullvad-relay

Stateless Relay for Mullvad Servers, allowing for automatic server rotation.


## Usage

```

```

## Building

The OpenAPI client for the Mullvad API is pulled and generated dynamically. the OpenApi CLI tool must be available. Run the following before attempting to build.

```
sh ./mullvad-client-stub.sh
```

This will generate the crated under `.generated/crates`. After this is done, run:

```
cargo build
```

to build the necessary binaries.
