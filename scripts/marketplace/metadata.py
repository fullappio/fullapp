"""Presentation fields shared by the native and browser catalogues."""
# Published cards in the marketplace's Featured collections at capture time.
FEATURED = {
    "1Eeqnrfmq7mxFo2Y9B1Z", "ITGGXshlBT1ydLn42xDJ", "WfNCaCxXYzYt1jEofZmL",
    "ZVBmWMGpXe6vqnASRHDA", "7zGelBCZegMNkfBNRGET", "8doEh16pNyhYwDF0WEID",
    "cNlm0zWW1Nfq11cFXBmp", "dm1cuOwYzDv6yQL2QOFb",
}


def details(item):
    return dict(
        starter=item["type"] == "SAMPLE_APP" and "Official FlutterFlow Template" in item["name"],
        featured=item["objectID"] in FEATURED,
        platforms=item.get("supported_platforms") or [],
        features=item.get("flutterflow_features") or [],
        services=item.get("third_party_services") or [],
        objects={v["type"]: len(v.get("identifiers") or []) for v in item.get("objects") or [] if "type" in v},
        ratings=item.get("ratings") or {},
        updated=(item.get("last_updated") or "")[:10],
        demo=item.get("run_mode_url") or "",
        documentation=item.get("documentation_url") or "",
    )

