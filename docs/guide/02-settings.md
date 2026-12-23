[Guide](README.md) / 2 of 10

# Reuse a definition

Turn retries off while developing and keep three retries in production. Both configurations should use the same rule about the type of the setting.

Open [clients.garns](../../examples/guide/clients.garns). The `Client` definition from chapter 1 is unchanged. Here are the new selections and the names we want to inspect.

```garns
create Client[0] as Development
create Client[3] as Production

module View {
    public alias LocalRetries = Development.RetryLimit
    public alias LiveRetries = Production.RetryLimit
}
```

Read `Development.RetryLimit` from left to right. `Development` selects the client created with `0`. Its public member `RetryLimit` refers to the parameter `Retries`, so the result is `0`. The same lookup on `Production` gives `3`.

| Term | In this file |
|---|---|
| Definition | `Client` describes a reusable configuration. |
| Parameter | `value Retries: Integer` specifies a name and the type of value it accepts. |
| Argument | `0` is one value supplied in square brackets. |
| Instance | `create` gives this use its own identity and name. |
| Alias | `LocalRetries` gives the selected result another name. It creates no new client. |

Why add `View`? The native reader starts from a plain module with no parameters. It cannot start directly from the created client `Production`. We use `View` to expose the settings we want to read. You can choose any name for that module.

```sh
python -m garns check examples/guide/clients.garns --require-complete
```

Expect zero errors and zero obligations. Now put quotes around the `3`. The text `"3"` looks like a number to a person, but the checker reports `E_CONSTANT_OPERAND_TYPE` at the argument. Remove the quotes and check again.

**Optional inspection.** With [native support](native.md), print the two values.

```sh
python examples/guide/read_settings.py clients
```

Look for `LocalRetries` equal to `0` and `LiveRetries` equal to `3`. The checker answers whether the file is valid. The reader asks the resolver for particular results.

**Choose your next task** · [A · Configure an application](03-startup.md) · [B · Check a database schema](06-schema.md)
