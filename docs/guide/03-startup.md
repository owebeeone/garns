[Guide](README.md) / A · General configuration / 3 of 10

# Set application startup parameters

A developer wants immediate feedback and detailed logs. Production should wait longer for a response. Put the common policy in one definition and let each environment choose where to depart from it.

Open [startup.garns](../../examples/guide/startup.garns) after [basic setup](01-first.md).

```garns
module Client[value Retries: Integer, value TimeoutMs: Integer = 1500,
              value LogLevel: Text = "info"] {
    public alias RetryLimit = Retries
    public alias Timeout = TimeoutMs
    public alias Logging = LogLevel
}

create Client[0, 250, "debug"] as Development
create Client[3] as Production
```

Arguments here are positional. Development supplies all three. Production supplies only the required first argument, so the two trailing defaults apply. `TimeoutMs` spells out the unit. The application must interpret that integer as milliseconds.

```sh
python -m garns check examples/guide/startup.garns --require-complete
```

Expect a clean check. With [native support](native.md), inspect what a startup program could read.

```sh
python examples/guide/read_settings.py startup
```

| Client | Retries | Timeout in ms | Logging |
|---|---:|---:|---|
| Development | 0 | 250 | debug |
| Production | 3 | 1,500 | info |

**Change the default** from `1500` to `2000`. Only `LiveTimeout` changes. An explicit argument wins over a default. Undo the edit.

**Try a bad override.** Replace `250` with `"fast"`. The strict check reports `E_CONSTANT_OPERAND_TYPE`. Restore `250`. A different mistake, such as `"deubg"`, still has type `Text`. A client that accepts only specific log levels needs a rule for that vocabulary. Type checking on its own cannot know the allowed choices.

The example reads settings. Starting a process, setting a timer and writing logs belong to the consuming application.

[Next · Describe a machine fleet →](04-fleet.md)
