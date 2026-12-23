[Guide](README.md) / B · Database configuration / 7 of 10

# Connect copies to books and describe reads

Two copies of *The Long Shelf* can sit in different places. The catalogue should store the title once while letting a librarian track each copy separately.

Open [copies.garns](../../examples/guide/database/copies.garns) after [checking the first schema](06-schema.md). It includes `Book` and `Books` from the previous lesson. These are example values to think through on paper.

| Copy barcode | Book identifier | Shelf | Condition |
|---|---:|---|---|
| C01 | 42 | A3 | New |
| C02 | 42 | absent | Worn |

```garns
    public enum Condition { New, Worn }
    public record Copy {
        barcode: Text
        book: identity[Books]
        shelf: optional Text
        state: Condition
    }
    public resource Copies of Copy {
        identity(barcode) supplied
    }
```

`barcode` identifies the physical copy. `book` refers to an identity from the `Books` resource. Both copies can point to 42 because the two **barcodes** distinguish them. The enum limits the condition vocabulary. The optional shelf lets you describe a copy waiting to be shelved.

## Describe an input and two ways to read

```garns
    public source Incoming of Book { key(id) }
    public query allBooks() { select { Books } }
    public query byTitle(wanted: Text) {
        select { Books as b where b.title == wanted }
    }
```

`Incoming` describes an external source of book records keyed by `id`. Declaring that source leaves reading the feed and importing records to a consumer. Both queries read `Books`. The second gives each candidate the local name `b` and keeps books whose title matches the argument. Two matches are possible because only the identifier must distinguish books.

```sh
python -m garns check examples/guide/database/copies.garns --require-complete
```

Expect zero errors and no outstanding obligations. Replace `identity[Books]` with `identity[Missing]`. The checker reports `E_NAME` at the missing resource on line 13. Restore `Books` and recheck.

This exercise checks whether the named collection exists in the schema. Only a system with access to the data can tell you whether it contains book 42 or run the lookup.

[Next · Share a catalogue between desks →](08-worlds.md)
