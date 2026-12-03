"""Write a replay session for the unapproved reference skirt PDF candidate."""
import json
from pathlib import Path
import sys


HOOK_RECIPE = (
    "let band_hook_x: length = band_cb_left + wb_extension / 2\n"
    "let band_bar_x: length = sa_cb + wb_extension / 2\n"
    "let band_closure_y: length = sa_waist + wb_width / 2\n"
)


def release_draft(draft):
    source = "0000000000000000000000000A"
    materials = {
        "shell": "0000000000000000000000000C",
        "interfacing": "0000000000000000000000000D",
    }
    back_partners = {
        "skirt_back_left": {"companion": "skirt_back_right", "handedness": "left"},
        "skirt_back_right": {"companion": "skirt_back_left", "handedness": "right"},
    }
    assignments = {}
    for piece in draft["pieces"]:
        name = piece["name"]
        fabric = "interfacing" if name == "waistband_interfacing" else "shell"
        if fabric == "interfacing":
            piece["attachment"] = {"method": "fused", "to": "waistband"}
        piece["cut_instructions"] = {
            "cutting_side": "face",
            "mirroring": back_partners.get(name, "single"),
            "fold_edge": "cf" if name == "skirt_front" else None,
            "fabric": fabric,
            "colorway": "natural",
        }
        assignments[name] = {"material_id": materials[fabric]}
        for label in piece.get("labels", []):
            label["text"] = label["text"].replace(
                "colorway not specified", "colorway natural"
            )
    draft["release_materials"] = {
        "declarations": [
            {"id": identity, "source": source, "revision": 1, "name": name}
            for name, identity in materials.items()
        ],
        "assignments": assignments,
    }
    draft["release_ease"] = {
        "id": "0000000000000000000000000B",
        "source": source,
        "revision": 1,
        "mappings": [
            {"body": "waist_girth", "garment_pom": "garment_waist",
             "ease": "ease_waist", "fit": "semi"},
            {"body": "hip_girth", "garment_pom": "garment_hip",
             "ease": "ease_hip", "fit": "semi"},
        ],
    }
    draft["release_fasteners"] = [
        {"name": "centre_back", "kind": "centred_zipper", "seam": "cb", "length": "zip_len"},
        {
            "name": "band_closure",
            "kind": "hook_and_bar",
            "hook": {
                "piece": "waistband",
                "at": ["band_hook_x", "band_closure_y"],
                "toward": ["band_right", "band_closure_y"],
            },
            "bar": {
                "piece": "waistband",
                "at": ["band_bar_x", "band_closure_y"],
                "toward": ["sa_cb", "band_closure_y"],
            },
        },
    ]
    draft["release_notions"] = [
        {"kind": "centred_zipper", "closure": "centre_back", "quantity": 1},
        {"kind": "hook_and_bar", "closure": "band_closure", "quantity": 1},
    ]
    return draft


def release_session():
    source = Path(__file__).with_name("session.json")
    session = json.loads(source.read_text(encoding="utf-8"))
    session["recipe"] += HOOK_RECIPE
    draft = next(step for step in session["steps"] if step["do"] == "draft")
    profile = {
        "profile_id": "reference-skirt-pdf",
        "schema_version": "2.0",
        "content_version": "1.0.0",
        "system": {
            "vendor": "Fixture",
            "product": "Reference skirt PDF",
            "version_range": ["1.x"],
        },
        "accepts": ["pdf-a0"],
        "constraints_ast": [],
        "composition": {
            "precedence": ["hard_restriction", "factory_override", "preference", "default"],
        },
        "parameters": [
            {"name": "units", "type": "enum", "domain": ["mm"],
             "state": "known", "value": "mm"},
            {"name": "seam_allowance_policy", "type": "enum",
             "domain": ["included", "excluded"], "state": "known", "value": "included"},
        ],
    }
    session["steps"] = [
        release_draft(draft),
        {"do": "stage_profile", "profile": profile},
        {"do": "save"},
        {
            "do": "prepare_release",
            "target": "pdf-a0",
            "layout": "a0",
            "factory_profile": {
                "path": "profiles/reference-skirt-pdf/1.0.0.json",
                "profile_id": profile["profile_id"],
                "schema_version": profile["schema_version"],
                "content_version": profile["content_version"],
            },
        },
        {"do": "save"},
    ]
    return session


if __name__ == "__main__":
    json.dump(release_session(), sys.stdout, indent=2, sort_keys=True)
    print()
