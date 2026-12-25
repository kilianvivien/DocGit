"""Rebuild the fictional plain-text corpus, or verify it with --check."""
import argparse
from pathlib import Path

ROOT = Path(__file__).parent / "documents"

# The same three sections can be reordered without losing their titles.
CASES = {
    "en-ferry": (
        "Winter ferry service agreement",
        [
            ("Timetable", "The operator shall publish departures at least {} days ahead.", "30", "45"),
            ("Funding", "The annual subsidy may not exceed €{}.", "1,145,000", "1,150,000"),
            ("Access", "All vessels must provide step-free boarding.", "", ""),
        ],
        "Passengers may request a printed timetable.",
        "Bicycles travel free of charge.",
    ),
    "fr-library": (
        "Convention des bibliothèques de Valdor",
        [
            ("Prêts", "La durée de prêt est fixée à {} jours.", "trente", "quinze"),
            ("Budget", "La dotation annuelle est plafonnée à {} euros.", "1 145 000", "1 150 000"),
            ("Accueil", "Chaque site organise une permanence le samedi.", "", ""),
        ],
        "Les cartes papier restent valables.",
        "Les ateliers sont gratuits.",
    ),
    "en-gardens": (
        "Community garden operating rules",
        [
            ("Allocation", "Each household may apply for {} plots per season.", "two", "three"),
            ("Water", "The daily allowance is {} litres per plot.", "25", "20"),
            ("Compost", "Only untreated plant material may enter the bins.", "", ""),
        ],
        "Keys are available at reception.",
        "Seed exchanges resume in April.",
    ),
    "fr-market": (
        "Règlement du marché des Saules",
        [
            ("Horaires", "Le marché ferme ses portes à {} heures.", "treize", "quatorze"),
            ("Tarif", "Le prix du mètre linéaire est fixé à {} euros.", "3,50", "4,20"),
            ("Entretien", "Les commerçants nettoient leur emplacement après la vente.", "", ""),
        ],
        "Le stationnement demeure payant.",
        "Les emballages sont recyclables.",
    ),
}


def document(case, returned):
    title, sections, removed, added = case
    lines = [title]
    order = [2, 0, 1] if returned else [0, 1, 2]
    for number, index in enumerate(order, 1):
        heading, sentence, old, new = sections[index]
        lines.extend([f"Article {number} · {heading}", sentence.format(new if returned else old)])
    lines.append(added if returned else removed)
    return "\n".join(lines) + "\n"


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true")
    args = parser.parse_args()
    for name, case in CASES.items():
        for variant in ("original", "returned"):
            path = ROOT / f"{name}-{variant}.txt"
            data = document(case, variant == "returned").encode("utf-8")
            if args.check:
                if not path.exists() or path.read_bytes() != data:
                    raise SystemExit(f"Outdated fixture: {path.name}")
            else:
                path.write_bytes(data)


if __name__ == "__main__":
    main()
