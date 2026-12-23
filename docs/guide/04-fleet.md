[Guide](README.md) / A · General configuration / 4 of 10

# Describe a fleet and select settings by role

A load balancer needs two upstream addresses. A worker needs a concurrency limit. Use one configuration to describe both roles, then ask for just the settings each role consumes.

```text
                           ┌── Blue   web-a.example   port 8080
Edge  (load balancer) ─────┤
                           └── Green  web-b.example   port 8080

Jobs  (worker)                 4 execution slots
```

## Separate reusable roles from this installation

Open [roles.garns](../../examples/guide/fleet/roles.garns) for the definitions and [main.garns](../../examples/guide/fleet/main.garns) for the installation. In the roles file, `export` makes a definition available to importers. Within a definition, `public` exposes a member to callers.

```garns
import "roles.garns" as Roles select {FrontEnd, Balancer, Worker}

module Defaults {
    public alias WebPort = 8080
}
create FrontEnd["web-a.example", Defaults.WebPort] as Blue
create FrontEnd["web-b.example", Defaults.WebPort] as Green
create Balancer[Blue, Green] as Edge
create Worker[4] as Jobs
```

The import path is relative to the importing file. `select` makes the three exported role names available directly. `Blue` and `Green` are separate instances. Both take their port from one definition. The balancer accepts two **components**, so it receives those existing instances.

```sh
python -m garns check examples/guide/fleet/main.garns --require-complete
```

The checker follows the import. Expect two files and a clean result. With [native support](native.md), run the reader.

```sh
python examples/guide/read_settings.py fleet
```

| Consumer | Values from the example | How the reader obtains them |
|---|---|---|
| Balancer | `web-a.example:8080` and `web-b.example:8080` | Follow `Edge.First` and `Edge.Second` to each address and port. |
| Worker | `4` | Read `Jobs.Concurrency`. |

The [reader](../../examples/guide/read_settings.py) requests all five scalar results for comparison. A consumer that needs only the worker setting can request just `View.WorkerSlots` using [chapter 10](10-automation.md).

**Try it.** Change `WebPort` to `9090`. Both upstream ports change. The worker still has four slots. Restore `8080`, then change `Green` to `Geen` only in the balancer arguments. `E_NAME` points at the broken connection. Fix the spelling and rerun the check.

A deployment system would still need to translate these values into each service’s format, choose machines and deliver the configuration. The example never contacts the hosts.

[Next · Share Wi-Fi settings →](05-wifi.md)
