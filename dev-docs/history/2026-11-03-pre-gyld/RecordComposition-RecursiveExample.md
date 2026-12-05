# Recursive record composition: two or four fields

30 October 2026. Proposed language example, not currently executable GARNS.
This uses existing shared specialization as the recursion driver. Structural
include, computed identifier positions and decimal conversion remain proposals.

```garns
module Fields<value N:Integer>;

specialize module Fields::<0> {
    public record Row {}
}

specialize<value N:Integer> module Fields::<N>
    requires evaluate(N > 0)
{
    public record Row {
        include Fields::<N - 1>.Row
        ["field" + decimal(N)]: Integer
    }
}

create Fields::<2> as two
create Fields::<4> as four
```

The partial specialization leaves N to be deduced and requires it to be positive.
The full specialization at zero stops recursion. A negative count has no viable
specialization. The generic primary is bodyless, so it supplies no accidental
fallback body. Both applications use exactly the same family definitions.

Expected effective records:

```garns
// two.Row
record Row { field1:Integer field2:Integer }

// four.Row
record Row {
    field1:Integer field2:Integer field3:Integer field4:Integer
}
```

For four, shape resolution depends on Fields::<3>.Row, then Fields::<2>.Row,
Fields::<1>.Row and Fields::<0>.Row. Returning from the base, each step adds one
field. This is composition, not a subtype or another storage allocation.
All names and the effective field table must exist before dependent function
bodies are validated. Shared authored templates remain unchanged.

This demonstrates why a list expansion construct is not required for count-driven
generation. A list-driven API would additionally need element access or another
supported decomposition mechanism. Compiler recursion/resource budgets still
apply; arbitrary finite counts do not imply unlimited compiler capacity.

No compiler execution is claimed for this sketch. The executable current-feature
probe in RecordComposition-Probe.md separately establishes the flat-record target
and the existing trait/graph gap. A production proof must implement composition,
computed identifiers and deterministic conversion, then test the two/four cases,
zero/negative counts, identity/provenance, collisions and dependent body validation.
