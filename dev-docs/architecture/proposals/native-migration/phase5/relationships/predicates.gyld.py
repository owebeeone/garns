"""Switch whole-library runtime predicates following switch.gyld.py Reproductions.predicate."""
from gyld import Component, model, use


class LibraryPredicates(Component):
    scope = 'Owner requested tackling whole-library predicate checking now and assessing whether more redesign is required. Focused implementation in the Rust library and selected runtime checker, tests and evidence only. Parser, scheduler, graph format, Python semantics, SQL generation and dependencies stay unchanged. Other Switch gaps and Retirement remain separate.'
    cause = 'At 16d47a0 the exact IsLong example in switch.gyld.py with mainBuild reports E_NATIVE_REPORT_UNSUPPORTED at 1:12 and E_SCHEDULER_UNSUPPORTED at 1:79 on check. The selected walk already checks this expression. The library walk treats the predicate as unchecked and schedules its validator call as a constant.'
    solution = 'Reuse the selected runtime type walk in each library declaration environment for supported Boolean predicate bodies and type or intent validation expressions with $ or direct predicate calls. Validate parameters even in unused declarations. Never retry a handled validation expression as a constant. Keep other jobs including the carrier type. Check the Boolean result of scheduled constant requirements. Selected analysis retains annotations, library checks have no publication side effects.'
    bindings = 'A missing generic type is distinct from an invalid argument or absent name. Mark an obligation on dependent uses, including when checking a concrete argument against a dependent parameter. Continue checking independent operands. Recheck concrete instantiations in their own environments. Preserve applied type arguments for compatibility checks, even when declarations coincide. Keep the original open definition visible to require-complete.'
    limits = 'This reuses the existing supported runtime expression language. It does not add conditional or dotted expressions, external slot analysis in library mode, new builtin or operator semantics, or implicit invocation of bare validator names. Existing unsupported cases must not become successful by skipping checks. See strings.gyld.py for string policy. No general resolver redesign indicated.'


@model
class RelationshipPredicates(Component):
    scope = use(LibraryPredicates)
