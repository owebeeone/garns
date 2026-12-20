# Evidence for round four State P2-1

Run with tests on PYTHONPATH against the clean installed wheel in verdict.gyld.py. Expected equal sequences. Observed [0, 1] live and [1, 0] imported. The shared target identity assertion passes.

```python
from test_graph_publication import *
sources = {
 "shared.garns": ("module D {public record R {id:Text} public resource Rows of R {identity(id) supplied}} "
                  "export create D as d export module P {public record Child {id:Text parent:identity[d.Rows] inverse kids} public resource Children of Child {identity(id) supplied}}"),
 "left0.garns": 'import "shared.garns" as Common export create Common.P as p',
 "right.garns": 'import "shared.garns" as Common export create Common.P as p',
 "main.garns": 'import "left0.garns" as L import "right.garns" as R world App {record A {a:identity[L.p.Children] b:identity[R.p.Children]}}'+ROOT,
}
live = resolve_application_sources(sources, "main.garns")
for graph in (live,from_graph_json(live.to_json())):
 parents = [f.relationship_target.fields()[1] for f in graph.world("App").find(("A",)).fields()]
 assert parents[0].relationship_target.identity == parents[1].relationship_target.identity
 ids = [f.identity for f in parents]
 print([ids.index(f.identity) for f in parents[0].relationship_target.inverse_fields()])
```
