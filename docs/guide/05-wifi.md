[Guide](README.md) / A · General configuration / 5 of 10

# Share one Wi-Fi profile

The lobby and study should advertise the same staff network. The café should keep its guest network even when the staff network is renamed. Each access point has its own location.

Open [wifi.garns](../../examples/guide/wifi.garns). An SSID is the name a device sees when browsing Wi-Fi networks. This example uses names and locations only.

```garns
module Network[value Name: Text] {
    public alias Ssid = Name
}
module AccessPoint[public component Profile, value Room: Text] {
    public alias Location = Room
}
create Network["Library"] as Staff
create Network["Library Guest"] as Guest
create AccessPoint[Staff, "Lobby"] as Lobby
create AccessPoint[Staff, "Study"] as Study
create AccessPoint[Guest, "Cafe"] as Cafe
```

There is one `create` for `Staff`. Both `Lobby` and `Study` receive that same component. The `public component` parameter lets a reader follow `Lobby.Profile.Ssid`. The separate `Room` argument belongs to the access point. Two independent profiles with equal name strings would still be two profiles.

```sh
python -m garns check examples/guide/wifi.garns --require-complete
```

Expect zero errors and zero obligations. With [native support](native.md), run this command before and after each edit.

```sh
python examples/guide/read_settings.py wifi
```

## Predict the effect of a change

Change only `Network["Library"]` to `Network["Campus"]`. Leave the guest line alone.

| Access point | Before | After | Location |
|---|---|---|---|
| Lobby | Library | Campus | Lobby |
| Study | Library | Campus | Study |
| Cafe | Library Guest | Library Guest | Cafe |

Now change the quoted room `"Study"` to `"Upstairs"`. Only `StudyRoom` changes. The instance still has the name `Study`. Its network still comes from `Staff`.

**Troubleshoot.** If the café also changed, check which component it receives. Passing `Staff` in place of `Guest` is legal but expresses the wrong intention. Restore `Guest`, then undo the two earlier edits. Comparing the resolved results catches a mistake a type check alone cannot detect.

GARNS has described the desired settings. A separate adapter would have to apply them to a particular router or access point.

[Continue with database configuration →](06-schema.md) · [Jump to automation](10-automation.md)
