"""Assembly only: no duplicated domain information."""
from gyld import Component, use
from garns_state_requirements_causal_l import (
    CausalTL001,
    CausalTL002,
)
from garns_state_requirements_language_d8 import (
    LanguageD8,
)
from garns_state_requirements_language_h1 import (
    LanguageH1,
)
from garns_state_requirements_language_h2 import (
    LanguageH2,
    LanguageH2Part1,
)
from garns_state_requirements_language_h2_2 import (
    LanguageH2Part2,
)
from garns_state_requirements_language_h3 import (
    LanguageH3,
)
from garns_state_requirements_language_h4 import (
    LanguageH4,
)
from garns_state_requirements_language_h5 import (
    LanguageH5,
)
from garns_state_requirements_language_h6 import (
    LanguageH6,
)
from garns_state_requirements_packdiagnostics import (
    PackDiagnostics,
)
from garns_state_requirements_unchanged_variadic import (
    UnchangedVariadic,
)
from garns_state_requirements_variadicacceptance import (
    VariadicAcceptance,
    VariadicAcceptancePart1,
)
from garns_state_requirements_variadicacceptance_2 import (
    VariadicAcceptancePart2,
    VariadicAcceptancePart3,
)
from garns_state_requirements_variadicexclusions import (
    VariadicExclusions,
)

class StateIndex4(Component):
    """Flat root slots; record ownership is not code/deployment ownership."""
    languaged8 = use(LanguageD8)
    languageh1 = use(LanguageH1)
    languageh2 = use(LanguageH2)
    languageh2part1 = use(LanguageH2Part1)
    languageh2part2 = use(LanguageH2Part2)
    languageh3 = use(LanguageH3)
    languageh4 = use(LanguageH4)
    languageh5 = use(LanguageH5)
    languageh6 = use(LanguageH6)
    packdiagnostics = use(PackDiagnostics)
    variadicacceptance = use(VariadicAcceptance)
    variadicacceptancepart1 = use(VariadicAcceptancePart1)
    variadicacceptancepart2 = use(VariadicAcceptancePart2)
    variadicacceptancepart3 = use(VariadicAcceptancePart3)
    variadicexclusions = use(VariadicExclusions)
    unchangedvariadic = use(UnchangedVariadic)
    causaltl001 = use(CausalTL001)
    causaltl002 = use(CausalTL002)
