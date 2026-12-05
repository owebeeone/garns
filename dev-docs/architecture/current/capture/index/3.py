"""Assembly only: no duplicated domain information."""
from gyld import Component, use
from garns_state_requirements_language_d1 import (
    LanguageD1,
    LanguageD1Part1,
    LanguageD1Part2,
)
from garns_state_requirements_language_d2 import (
    LanguageD2,
)
from garns_state_requirements_language_d3 import (
    LanguageD3,
)
from garns_state_requirements_language_d4 import (
    LanguageD4,
    LanguageD4Part1,
)
from garns_state_requirements_language_d4_2 import (
    LanguageD4Part2,
)
from garns_state_requirements_language_d5 import (
    LanguageD5,
)
from garns_state_requirements_language_d6 import (
    LanguageD6,
)
from garns_state_requirements_language_d7 import (
    LanguageD7,
)
from garns_state_requirements_quality_r3 import (
    QualityR3Part1,
)
from garns_state_requirements_quality_r3_2 import (
    QualityR3Part2,
)
from garns_state_requirements_quality_r4 import (
    QualityR4,
)
from garns_state_requirements_quality_r5 import (
    QualityR5,
)
from garns_state_requirements_quality_r6 import (
    QualityR6,
)
from garns_state_requirements_quality_r7 import (
    QualityR7,
)
from garns_state_requirements_quality_r8 import (
    QualityR8,
)

class StateIndex3(Component):
    """Flat root slots; record ownership is not code/deployment ownership."""
    qualityr3part1 = use(QualityR3Part1)
    qualityr3part2 = use(QualityR3Part2)
    qualityr4 = use(QualityR4)
    qualityr5 = use(QualityR5)
    qualityr6 = use(QualityR6)
    qualityr7 = use(QualityR7)
    qualityr8 = use(QualityR8)
    languaged1 = use(LanguageD1)
    languaged1part1 = use(LanguageD1Part1)
    languaged1part2 = use(LanguageD1Part2)
    languaged2 = use(LanguageD2)
    languaged3 = use(LanguageD3)
    languaged4 = use(LanguageD4)
    languaged4part1 = use(LanguageD4Part1)
    languaged4part2 = use(LanguageD4Part2)
    languaged5 = use(LanguageD5)
    languaged6 = use(LanguageD6)
    languaged7 = use(LanguageD7)
