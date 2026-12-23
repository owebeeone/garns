[Guide](README.md) / B · Database configuration / 6 of 10

# Check your first database schema

A lending library needs a catalogue. Two books can have the same title, so the library gives each book a number. We want to catch mistakes in the description before anyone writes a migration.

Complete the [basic setup](01-first.md). You can start here without working through the fleet or Wi-Fi examples. Open [books.garns](../../examples/guide/database/books.garns). This is the whole schema.

```garns
module Catalogue {
    public record Book {
        id: Integer
        title: Text
    }
    public resource Books of Book {
        identity(id) supplied
    }
}
```

`Book` describes **one value**. Every book has an integer `id` and a text `title`. `Books` describes **a collection** of those values. The resource declares which field identifies an item. With `supplied`, the caller provides the identifier.

For example, a caller could supply `42` and `"The Long Shelf"`. Correcting the title would leave the identifier unchanged. A reference to item 42 could still point to the same book.

```sh
python -m garns check examples/guide/database/books.garns --require-complete
```

Expect a clean result. Try spelling `Text` as `Txe`. The checker reports `E_NAME` at line 4, column 16. Restore `Text` and run the command again.

## Add an optional field

Insert `subtitle: optional Text` on its own line below `title: Text`. Check again. The new field can hold a text value or be absent. You have left the identity rule alone. Undo the edit before moving on.

The checker validates declarations and references. It has no rows to inspect and creates no tables. A storage implementation would have to enforce uniqueness when data arrives.

[Next · Connect copies to books →](07-reads.md) · [Command reference](reference.md)
