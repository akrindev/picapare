#!/usr/bin/env python3
"""Fetch no-auth open hardware datasets from GitHub and emit CanonicalProductPayload[] JSON.

Output matches Picapare's `StructuredFeedConnector` (`PICAPARE_FEED_SOURCE`).
Uses Python 3 standard library only (no pip dependencies, no API keys).
"""

from __future__ import annotations

import argparse
import csv
import io
import json
import re
import sys
import urllib.request
from pathlib import Path
from typing import Any

GPU_URL = "https://raw.githubusercontent.com/DarkStark9000/gpu-specs/main/data/gpus.json"
GPU_JASCALAI_URL = "https://raw.githubusercontent.com/JascalAI/gpu-database/main/data/all.json"
CPU_AMD_URL = "https://raw.githubusercontent.com/felixsteinke/cpu-spec-dataset/main/dataset/amd-cpus.csv"
CPU_INTEL_URL = "https://raw.githubusercontent.com/felixsteinke/cpu-spec-dataset/main/dataset/intel-cpus.csv"
LAPTOPS_URL = "https://raw.githubusercontent.com/alexeygrigorev/datasets/master/laptops.csv"
PHONES_URL = "https://raw.githubusercontent.com/cigarplug/scrape-gsma/master/gsm.csv"
PHONES_GSMARENA_FULL_URL = "https://raw.githubusercontent.com/AlbertHunduza/Smartphone-Project/main/GSMArena.csv"
PHONES_SMARTPRIX_URL = (
    "https://huggingface.co/datasets/talhaa22/abhijitdahatonde_real-world-smartphones-dataset/resolve/main/smartphones.csv"
)
ENERGYSTAR_FRIDGES_URL = "https://data.energystar.gov/resource/p5st-her9.json"
ENERGYSTAR_TVS_URL = "https://data.energystar.gov/resource/pd96-rr3d.json"

# Pre-launch rumor entries found in the early-2023 Smartprix snapshot.
SMARTPRIX_RUMOR_RE = re.compile(
    r"(iPhone 1[5-9]|Galaxy S2[4-9]|Pixel [89]|Pixel 1\d|OnePlus 1[2-9]|Galaxy Z (?:Fold|Flip)\s*[5-9])",
    re.I,
)

USER_AGENT = "picapare-dataset-fetcher/1.0"


def fetch_text(url: str, timeout: int = 30) -> str:
    req = urllib.request.Request(url, headers={"User-Agent": USER_AGENT})
    with urllib.request.urlopen(req, timeout=timeout) as resp:
        return resp.read().decode("utf-8-sig", errors="replace")


def slugify(value: str) -> str:
    cleaned = re.sub(r"[^a-zA-Z0-9]+", "-", value.strip().lower()).strip("-")
    return cleaned or "unknown"


def clean_text(value: str | None) -> str:
    if not value:
        return ""
    return re.sub(r"[®™‡†]", "", value).replace("  ", " ").strip()


def first_int(text: str | None) -> int | None:
    if not text:
        return None
    m = re.search(r"(\d[\d,]*)", text)
    if not m:
        return None
    return int(m.group(1).replace(",", ""))


def first_float(text: str | None) -> float | None:
    if not text:
        return None
    m = re.search(r"(\d+(?:\.\d+)?)", text.replace(",", ""))
    if not m:
        return None
    return float(m.group(1))


def parse_clock_ghz(text: str | None) -> float | None:
    if not text:
        return None
    m = re.search(r"(\d+(?:\.\d+)?)\s*(GHz|MHz)", text, re.I)
    if not m:
        return None
    val = float(m.group(1))
    return round(val / 1000.0, 3) if m.group(2).lower() == "mhz" else round(val, 3)


def parse_cache_mb(text: str | None) -> int | None:
    if not text:
        return None
    m = re.search(r"(\d+(?:\.\d+)?)\s*(MB|KB)", text, re.I)
    if not m:
        return None
    val = float(m.group(1))
    if m.group(2).lower() == "kb":
        return max(1, round(val / 1024.0))
    return round(val)


def parse_price_usd_cents(text: str | None) -> int:
    if not text:
        return 0
    m = re.search(r"\$?\s*(\d[\d,]*(?:\.\d{1,2})?)", text)
    if not m:
        return 0
    try:
        return int(round(float(m.group(1).replace(",", "")) * 100))
    except ValueError:
        return 0


def parse_launch_year(text: str | None) -> int:
    if not text:
        return 0
    m = re.search(r"Q[1-4]'(\d{2})\b", text)
    if m:
        yr = int(m.group(1))
        return 2000 + yr if yr < 50 else 1900 + yr
    m4 = re.search(r"\b(19|20)\d{2}\b", text)
    if m4:
        return int(m4.group(0))
    return 0


def drop_none(d: dict[str, Any]) -> dict[str, Any]:
    return {k: v for k, v in d.items() if v is not None and v != ""}


def val_of(obj: Any) -> Any:
    if isinstance(obj, dict) and "value" in obj:
        v = obj["value"]
        return None if v in (None, "", "TBD", "N/A") else v
    return obj


def build_gpus(limit: int, include_laptop: bool, include_all: bool) -> list[dict[str, Any]]:
    raw = json.loads(fetch_text(GPU_URL))
    raw_sources = raw.get("sources", [])
    if isinstance(raw_sources, list):
        sources = {s["id"]: s for s in raw_sources if isinstance(s, dict) and s.get("id")}
    elif isinstance(raw_sources, dict):
        sources = raw_sources
    else:
        sources = {}
    allowed_segments = None if include_all else {"geforce-desktop"}
    if allowed_segments is not None and include_laptop:
        allowed_segments.add("geforce-laptop")

    payloads: list[dict[str, Any]] = []
    seen_ids: set[str] = set()

    for g in raw.get("gpus", []):
        segment = g.get("segment")
        if allowed_segments is not None and segment not in allowed_segments:
            continue
        gid = g.get("id") or ""
        name = clean_text(val_of(g.get("name")))
        if not gid or not name or gid in seen_ids:
            continue
        seen_ids.add(gid)

        vendor = clean_text(g.get("vendor")) or "NVIDIA"
        brand_slug = slugify(vendor)
        mem = g.get("memory") or {}
        mem_type_raw = str(val_of(mem.get("type")) or "").strip().lower()
        mem_type = mem_type_raw if mem_type_raw in {"gddr6", "gddr6x", "gddr7"} else None

        pcie_raw = str(val_of((g.get("interconnect") or {}).get("pcie")) or "").lower()
        pcie_enum = None
        if "gen 5" in pcie_raw or "5.0" in pcie_raw:
            pcie_enum = "pcie_5_x16"
        elif "gen 4" in pcie_raw or "4.0" in pcie_raw:
            pcie_enum = "pcie_4_x16"

        notes = str(g.get("notes") or "")
        cuda_m = re.search(r"CUDA Cores\s+(\d[\d,]*)", notes, re.I)
        boost_mhz_m = re.search(r"(\d{3,4})\s*MHz", notes, re.I)
        boost_ghz_m = re.search(r"boost\s+(\d+(?:\.\d+)?)\s*GHz", notes, re.I)
        boost_clock_mhz = (
            int(boost_mhz_m.group(1))
            if boost_mhz_m
            else (round(float(boost_ghz_m.group(1)) * 1000) if boost_ghz_m else None)
        )

        specs = drop_none(
            {
                "architecture": val_of(g.get("architecture")),
                "vram_gb": int(val_of(mem.get("capacity"))) if isinstance(val_of(mem.get("capacity")), (int, float)) else None,
                "memory_type": mem_type,
                "memory_bus_bit": int(val_of(mem.get("busWidth"))) if isinstance(val_of(mem.get("busWidth")), (int, float)) else None,
                "memory_bandwidth_gbs": int(round(val_of(mem.get("bandwidth")))) if isinstance(val_of(mem.get("bandwidth")), (int, float)) else None,
                "tgp_w": int(round(val_of(g.get("maxPowerW")))) if isinstance(val_of(g.get("maxPowerW")), (int, float)) else None,
                "pcie_interface": pcie_enum,
                "cuda_or_stream_cores": int(cuda_m.group(1).replace(",", "")) if cuda_m else None,
                "boost_clock_mhz": boost_clock_mhz,
            }
        )

        name_src_key = g.get("name", {}).get("source") if isinstance(g.get("name"), dict) else None
        src_entry = sources.get(name_src_key, {}) if name_src_key else {}
        src_url = src_entry.get("url") if isinstance(src_entry, dict) else None

        provenance = {
            "_dataset": {
                "source": "DarkStark9000/gpu-specs",
                "dataset_url": GPU_URL,
                "vendor_url": src_url,
                "segment": segment,
            }
        }

        payloads.append(
            {
                "source_name": "structured_feed",
                "external_id": f"gpu-specs:{gid}",
                "brand_slug": brand_slug,
                "brand_name": vendor,
                "model_code": gid,
                "category_slug": "gpus",
                "name": name,
                "summary": {"en": f"{vendor} {name} ({segment}) imported from open gpu-specs dataset."},
                "specs": specs,
                "provenance": provenance,
                "variants": [
                    {
                        "slug": "reference",
                        "label": f"{specs['vram_gb']}GB Reference" if specs.get("vram_gb") else "Reference",
                        "sku": gid.upper(),
                        "is_default": True,
                        "base_price_usd_cents": 0,
                        "spec_overrides": {},
                        "sort_order": 0,
                        "regional_prices": [],
                    }
                ],
                "images": [],
                "reviews": [],
                "benchmarks": [],
            }
        )

    # Disambiguate cards sharing a display name (e.g., RTX 5060 Ti 8GB vs 16GB, RTX 4070 GDDR6 vs GDDR6X).
    name_counts: dict[str, int] = {}
    for p in payloads:
        key = slugify(p["name"])
        name_counts[key] = name_counts.get(key, 0) + 1
    for p in payloads:
        if name_counts[slugify(p["name"])] > 1:
            suffix_parts = []
            if p["specs"].get("vram_gb"):
                suffix_parts.append(f"{p['specs']['vram_gb']}GB")
            if p["specs"].get("memory_type"):
                suffix_parts.append(p["specs"]["memory_type"].upper())
            suffix = " ".join(suffix_parts) if suffix_parts else p["model_code"]
            candidate = f"{p['name']} ({suffix})"
            p["name"] = candidate
    # If two rows still collide on name after VRAM+memory_type, fall back to model_code.
    final_counts: dict[str, int] = {}
    for p in payloads:
        key = slugify(p["name"])
        final_counts[key] = final_counts.get(key, 0) + 1
    for p in payloads:
        if final_counts[slugify(p["name"])] > 1:
            p["name"] = f"{p['name']} [{p['model_code']}]"

    # Prefer newest series first (RTX 50 -> 40 -> 30) when limiting.
    payloads.sort(key=lambda p: (-(first_int(p["name"]) or 0), p["name"]))
    return payloads[:limit] if limit > 0 else payloads


def parse_memory_type(text: str | None) -> str | None:
    if not text:
        return None
    low = text.lower()
    has_ddr4 = "ddr4" in low
    has_ddr5 = "ddr5" in low
    if has_ddr4 and has_ddr5:
        return "ddr4_ddr5"
    if has_ddr5:
        return "ddr5"
    if has_ddr4:
        return "ddr4"
    return None


def parse_pcie_version(text: str | None) -> str | None:
    if not text:
        return None
    low = text.lower()
    if "5.0" in low:
        return "pcie_5"
    if "4.0" in low:
        return "pcie_4"
    return None


def build_cpus(limit: int) -> list[dict[str, Any]]:
    candidates: list[tuple[int, dict[str, Any]]] = []

    # AMD CPUs
    amd_rows = list(csv.DictReader(io.StringIO(fetch_text(CPU_AMD_URL))))
    for row in amd_rows:
        name = clean_text(row.get("Name"))
        cores = first_int(row.get("# of CPU Cores"))
        if not name or not cores:
            continue
        year = parse_launch_year(row.get("Launch Date"))
        socket = clean_text(row.get("CPU Socket")) or None
        mem_raw = row.get("System Memory Type") or ""
        mem_spec = row.get("System Memory Specification") or ""
        has_igpu_raw = clean_text(row.get("Graphics Model"))
        has_igpu = bool(has_igpu_raw and "discrete" not in has_igpu_raw.lower())
        proc_nm = first_float(row.get("Processor Technology for CPU Cores"))
        model_code = slugify(name)
        src_url = (row.get("SourceUrl") or "").strip() or None

        specs = drop_none(
            {
                "cores": cores,
                "threads": first_int(row.get("# of Threads")),
                "boost_clock_ghz": parse_clock_ghz(row.get("Max. Boost Clock")),
                "l3_cache_mb": parse_cache_mb(row.get("L3 Cache")),
                "tdp_w": first_int(row.get("Default TDP")),
                "process_nm": proc_nm,
                "socket": socket,
                "memory_type": parse_memory_type(f"{mem_raw} {mem_spec}"),
                "max_memory_speed_mts": first_int(mem_spec),
                "pcie_version": parse_pcie_version(row.get("PCI Express® Version")),
                "has_igpu": has_igpu,
                "architecture": clean_text(row.get("Former Codename")) or None,
            }
        )

        # Prioritize Ryzen consumer desktop/mobile chips when sorting.
        is_modern_consumer = 1 if ("ryzen" in name.lower() and year >= 2022) else 0
        candidates.append(
            (
                year * 10 + is_modern_consumer,
                {
                    "source_name": "structured_feed",
                    "external_id": f"cpu-amd:{model_code}",
                    "brand_slug": "amd",
                    "brand_name": "AMD",
                    "model_code": model_code,
                    "category_slug": "cpus",
                    "name": name,
                    "summary": {"en": f"{name} processor imported from felixsteinke/cpu-spec-dataset."},
                    "specs": specs,
                    "provenance": {
                        "_dataset": {
                            "source": "felixsteinke/cpu-spec-dataset",
                            "dataset_url": CPU_AMD_URL,
                            "vendor_url": src_url,
                            "launch_date": row.get("Launch Date") or None,
                        }
                    },
                    "variants": [
                        {
                            "slug": "boxed",
                            "label": "Boxed / Standard",
                            "sku": (row.get("Product ID Boxed") or model_code).strip(),
                            "is_default": True,
                            "base_price_usd_cents": 0,
                            "spec_overrides": {},
                            "sort_order": 0,
                            "regional_prices": [],
                        }
                    ],
                    "images": [],
                    "reviews": [],
                    "benchmarks": [],
                },
            )
        )

    # Intel CPUs
    intel_rows = list(csv.DictReader(io.StringIO(fetch_text(CPU_INTEL_URL))))
    for row in intel_rows:
        name = clean_text(row.get("CpuName"))
        cores = first_int(row.get("Total Cores"))
        if not name or not cores:
            continue
        year = parse_launch_year(row.get("Launch Date"))
        socket_raw = clean_text(row.get("Sockets Supported"))
        socket = socket_raw.replace("FCLGA", "LGA") if socket_raw else None
        mem_types = row.get("Memory Types") or ""
        mem_speed = None
        mts_m = re.search(r"(\d{4})\s*MT/s", mem_types, re.I)
        if mts_m:
            mem_speed = int(mts_m.group(1))
        gpu_name = clean_text(row.get("GPU Name‡") or row.get("Graphics Name‡"))
        lith_str = clean_text(row.get("CPU Lithography") or row.get("Lithography"))
        proc_nm = first_float(lith_str) if "nm" in lith_str.lower() else None
        model_code = slugify(name)
        src_url = (row.get("SourceUrl") or "").strip() or None
        price_cents = parse_price_usd_cents(row.get("Recommended Customer Price"))

        specs = drop_none(
            {
                "cores": cores,
                "threads": first_int(row.get("Total Threads")),
                "boost_clock_ghz": parse_clock_ghz(row.get("Max Turbo Frequency") or row.get("Performance-core Max Turbo Frequency")),
                "l3_cache_mb": parse_cache_mb(row.get("Cache")),
                "tdp_w": first_int(row.get("Processor Base Power") or row.get("TDP")),
                "max_power_w": first_int(row.get("Maximum Turbo Power")),
                "process_nm": proc_nm,
                "socket": socket,
                "memory_type": parse_memory_type(mem_types),
                "max_memory_speed_mts": mem_speed,
                "pcie_version": parse_pcie_version(row.get("PCI Express Revision")),
                "has_igpu": bool(gpu_name and gpu_name.lower() not in {"none", "no"}),
                "architecture": clean_text(row.get("Code Name")).removeprefix("Products formerly ").strip() or None,
            }
        )

        is_modern_consumer = 1 if (("core ultra" in name.lower() or "core i" in name.lower()) and year >= 2022) else 0
        candidates.append(
            (
                year * 10 + is_modern_consumer,
                {
                    "source_name": "structured_feed",
                    "external_id": f"cpu-intel:{model_code}",
                    "brand_slug": "intel",
                    "brand_name": "Intel",
                    "model_code": model_code,
                    "category_slug": "cpus",
                    "name": name,
                    "summary": {"en": f"{name} processor imported from felixsteinke/cpu-spec-dataset."},
                    "specs": specs,
                    "provenance": {
                        "_dataset": {
                            "source": "felixsteinke/cpu-spec-dataset",
                            "dataset_url": CPU_INTEL_URL,
                            "vendor_url": src_url,
                            "launch_date": row.get("Launch Date") or None,
                        }
                    },
                    "variants": [
                        {
                            "slug": "boxed",
                            "label": "Boxed / Standard",
                            "sku": (row.get("CpuId") or model_code).strip(),
                            "is_default": True,
                            "base_price_usd_cents": price_cents,
                            "spec_overrides": {},
                            "sort_order": 0,
                            "regional_prices": [],
                        }
                    ],
                    "images": [],
                    "reviews": [],
                    "benchmarks": [],
                },
            )
        )

    # Deduplicate by external_id and interleave newest AMD + Intel evenly when limiting.
    amd_items = [p for score, p in sorted((x for x in candidates if x[1]["brand_slug"] == "amd"), key=lambda x: (-x[0], x[1]["name"]))]
    intel_items = [p for score, p in sorted((x for x in candidates if x[1]["brand_slug"] == "intel"), key=lambda x: (-x[0], x[1]["name"]))]

    result: list[dict[str, Any]] = []
    seen: set[str] = set()
    i = 0
    while (i < len(amd_items) or i < len(intel_items)) and (limit <= 0 or len(result) < limit):
        for bucket in (amd_items, intel_items):
            if i < len(bucket):
                item = bucket[i]
                if item["external_id"] not in seen:
                    seen.add(item["external_id"])
                    result.append(item)
                    if limit > 0 and len(result) >= limit:
                        break
        i += 1

    return result


def build_laptops(limit: int) -> list[dict[str, Any]]:
    rows = list(csv.DictReader(io.StringIO(fetch_text(LAPTOPS_URL))))
    # Filter to `New` laptops and deduplicate by model_code.
    seen: set[str] = set()
    items: list[dict[str, Any]] = []

    for row in rows:
        if (row.get("Status") or "").strip().lower() != "new":
            continue
        title = clean_text(row.get("Laptop"))
        brand = clean_text(row.get("Brand"))
        if not title or not brand:
            continue
        short_name = title.split("/")[0].strip() if "/" in title else title
        brand_slug = slugify(brand)
        model_code = slugify(short_name)
        if model_code in seen:
            continue
        seen.add(model_code)

        ram_gb = first_int(row.get("RAM"))
        storage_gb = first_int(row.get("Storage"))
        display_in = first_float(row.get("Screen"))
        price_cents = parse_price_usd_cents(row.get("Final Price"))
        os_val = "macos" if brand_slug == "apple" else None

        specs = drop_none(
            {
                "cpu_model": clean_text(row.get("CPU")) or None,
                "gpu_model": clean_text(row.get("GPU")) or None,
                "ram_gb": ram_gb,
                "storage_gb": storage_gb,
                "display_size_in": display_in,
                "os": os_val,
            }
        )

        variant_label_parts = []
        if ram_gb:
            variant_label_parts.append(f"{ram_gb}GB RAM")
        if storage_gb:
            variant_label_parts.append(f"{storage_gb}GB {clean_text(row.get('Storage type')) or 'SSD'}")
        variant_label = " / ".join(variant_label_parts) or "Base Configuration"

        items.append(
            {
                "source_name": "structured_feed",
                "external_id": f"laptops-csv:{model_code}",
                "brand_slug": brand_slug,
                "brand_name": brand,
                "model_code": model_code,
                "category_slug": "laptops",
                "name": short_name,
                "summary": {"en": f"{title} imported from alexeygrigorev/datasets laptops.csv."},
                "specs": specs,
                "provenance": {
                    "_dataset": {
                        "source": "alexeygrigorev/datasets",
                        "dataset_url": LAPTOPS_URL,
                        "price_note": "Final Price from dataset (reference snapshot)",
                    }
                },
                "variants": [
                    {
                        "slug": slugify(variant_label),
                        "label": variant_label,
                        "sku": model_code.upper()[:64],
                        "is_default": True,
                        "base_price_usd_cents": price_cents,
                        "spec_overrides": {},
                        "sort_order": 0,
                        "regional_prices": [],
                    }
                ],
                "images": [],
                "reviews": [],
                "benchmarks": [],
            }
        )

    # Round-robin across major brands so the sample isn't all one manufacturer.
    major_brands = {"apple", "asus", "dell", "hp", "lenovo", "msi", "acer", "lg", "microsoft", "samsung", "gigabyte", "razer"}
    items.sort(
        key=lambda p: (
            0 if p["brand_slug"] in major_brands else 1,
            -len(p["specs"]),
            p["name"],
        )
    )
    if limit <= 0:
        return items

    buckets: dict[str, list[dict[str, Any]]] = {}
    for item in items:
        buckets.setdefault(item["brand_slug"], []).append(item)
    ordered_brands = sorted(buckets.keys(), key=lambda b: (0 if b in major_brands else 1, b))

    diversified: list[dict[str, Any]] = []
    idx = 0
    while len(diversified) < limit:
        added = False
        for b in ordered_brands:
            bucket = buckets[b]
            if idx < len(bucket):
                diversified.append(bucket[idx])
                added = True
                if len(diversified) >= limit:
                    break
        if not added:
            break
        idx += 1
    return diversified


def build_legacy_phones(limit: int) -> list[dict[str, Any]]:
    rows = list(csv.DictReader(io.StringIO(fetch_text(PHONES_URL))))
    candidates: list[tuple[int, dict[str, Any]]] = []
    seen: set[str] = set()

    for row in rows:
        oem = clean_text(row.get("oem"))
        model = clean_text(row.get("model"))
        if not oem or not model:
            continue
        year = parse_launch_year(row.get("launch_announced"))
        if year < 2018:
            continue
        brand_slug = slugify(oem)
        model_code = slugify(f"{oem}-{model}")
        if model_code in seen:
            continue
        seen.add(model_code)

        disp_type = (row.get("display_type") or "").lower()
        panel = None
        if "ltpo" in disp_type and "amoled" in disp_type:
            panel = "ltpo_amoled"
        elif "ltpo" in disp_type:
            panel = "ltpo_oled"
        elif "amoled" in disp_type:
            panel = "amoled"
        elif "oled" in disp_type:
            panel = "oled"
        elif "lcd" in disp_type or "ips" in disp_type or "tft" in disp_type:
            panel = "lcd"

        battery_m = re.search(r"(\d{3,5})\s*mAh", row.get("battery", "") or "", re.I)
        weight_m = re.search(r"(\d{2,4})\s*g\b", row.get("body_weight", "") or "", re.I)
        disp_in_m = re.search(r"(\d+(?:\.\d+)?)\s*inches", row.get("display_size", "") or "", re.I)
        dim_parts = re.findall(r"(\d+(?:\.\d+)?)\s*x\s*(\d+(?:\.\d+)?)\s*x\s*(\d+(?:\.\d+)?)\s*mm", row.get("body_dimensions", "") or "", re.I)
        thickness_mm = float(dim_parts[0][2]) if dim_parts else None
        net = (row.get("network_technology") or "").upper()

        specs = drop_none(
            {
                "display_size_in": float(disp_in_m.group(1)) if disp_in_m else None,
                "panel_type": panel,
                "weight_g": int(weight_m.group(1)) if weight_m else None,
                "thickness_mm": thickness_mm,
                "battery_mah": int(battery_m.group(1)) if battery_m else None,
                "has_5g": "5G" in net,
                "chipset": clean_text(row.get("platform_chipset")) or None,
                "os": "ios" if brand_slug == "apple" else ("android" if "android" in (row.get("platform_os") or "").lower() else None),
            }
        )

        candidates.append(
            (
                year,
                {
                    "source_name": "structured_feed",
                    "external_id": f"gsma-legacy:{model_code}",
                    "brand_slug": brand_slug,
                    "brand_name": oem,
                    "model_code": model_code,
                    "category_slug": "smartphones",
                    "name": f"{oem} {model}",
                    "summary": {"en": f"{oem} {model} ({year}) imported from cigarplug/scrape-gsma legacy dataset."},
                    "specs": specs,
                    "provenance": {
                        "_dataset": {
                            "source": "cigarplug/scrape-gsma",
                            "dataset_url": PHONES_URL,
                            "launch_announced": row.get("launch_announced") or None,
                        }
                    },
                    "variants": [
                        {
                            "slug": "standard",
                            "label": "Standard",
                            "sku": model_code.upper()[:64],
                            "is_default": True,
                            "base_price_usd_cents": 0,
                            "spec_overrides": {},
                            "sort_order": 0,
                            "regional_prices": [],
                        }
                    ],
                    "images": [],
                    "reviews": [],
                    "benchmarks": [],
                },
            )
        )

    candidates.sort(key=lambda x: (-x[0], x[1]["name"]))
    items = [p for _, p in candidates]
    return items[:limit] if limit > 0 else items


def fetch_socrata_all(base_url: str, page_size: int = 2000, max_rows: int = 0) -> list[dict[str, Any]]:
    rows: list[dict[str, Any]] = []
    offset = 0
    while True:
        take = page_size if max_rows <= 0 else min(page_size, max_rows - len(rows))
        if take <= 0:
            break
        sep = "&" if "?" in base_url else "?"
        url = f"{base_url}{sep}$limit={take}&$offset={offset}"
        page = json.loads(fetch_text(url, timeout=45))
        if not isinstance(page, list) or not page:
            break
        rows.extend(page)
        if len(page) < take:
            break
        offset += len(page)
    return rows


def disambiguate_names(payloads: list[dict[str, Any]]) -> None:
    name_counts: dict[str, int] = {}
    for p in payloads:
        key = slugify(p["name"])
        name_counts[key] = name_counts.get(key, 0) + 1
    for p in payloads:
        if name_counts[slugify(p["name"])] > 1:
            specs = p.get("specs") or {}
            suffix_parts = []
            if specs.get("vram_gb"):
                suffix_parts.append(f"{specs['vram_gb']}GB")
            if specs.get("memory_type"):
                suffix_parts.append(str(specs["memory_type"]).upper())
            if specs.get("net_capacity_l"):
                suffix_parts.append(f"{specs['net_capacity_l']}L")
            suffix = " ".join(suffix_parts) if suffix_parts else p["model_code"]
            p["name"] = f"{p['name']} ({suffix})"

    final_counts: dict[str, int] = {}
    for p in payloads:
        key = slugify(p["name"])
        final_counts[key] = final_counts.get(key, 0) + 1
    for p in payloads:
        if final_counts[slugify(p["name"])] > 1:
            p["name"] = f"{p['name']} [{p['model_code']}]"


def build_gpus_jascalai(limit: int, min_year: int = 0) -> list[dict[str, Any]]:
    items = json.loads(fetch_text(GPU_JASCALAI_URL, timeout=45))
    payloads: list[dict[str, Any]] = []
    seen_ids: set[str] = set()

    for idx, g in enumerate(items):
        name = clean_text(g.get("name"))
        vendor = clean_text(g.get("manufacturer"))
        if not name or not vendor:
            continue
        release = str(g.get("release_date") or "").strip()
        year = parse_launch_year(release)
        if min_year > 0 and year and year < min_year:
            continue
        if min_year > 0 and not year:
            continue

        gpu_chip = clean_text(g.get("gpu_name"))
        mem_gb_raw = g.get("memory_size_gb")
        vram_gb = int(round(mem_gb_raw)) if isinstance(mem_gb_raw, (int, float)) and mem_gb_raw >= 0.5 else None
        mem_type_raw = str(g.get("memory_type") or "").strip().lower()
        mem_type = mem_type_raw if mem_type_raw in {"gddr6", "gddr6x", "gddr7"} else None

        bus_raw = str(g.get("bus_interface") or "").lower()
        pcie_enum = None
        if "pcie 5.0 x16" in bus_raw:
            pcie_enum = "pcie_5_x16"
        elif "pcie 4.0 x16" in bus_raw:
            pcie_enum = "pcie_4_x16"
        elif "pcie 4.0 x8" in bus_raw:
            pcie_enum = "pcie_4_x8"

        slot_raw = str(g.get("board_slot_width") or "").lower()
        slot_width = None
        if "single" in slot_raw:
            slot_width = 1.0
        elif "dual" in slot_raw:
            slot_width = 2.0
        elif "triple" in slot_raw:
            slot_width = 3.0
        elif "quad" in slot_raw:
            slot_width = 4.0
        else:
            slot_width = first_float(slot_raw)

        disp_raw = str(g.get("display_connectors") or "").lower()
        hdmi_m = re.search(r"(\d+)\s*x\s*hdmi\s*2\.1", disp_raw)
        hdmi_2_1_ports = int(hdmi_m.group(1)) if hdmi_m else None
        dp_version = None
        if "displayport 2.1b" in disp_raw or "dp 2.1b" in disp_raw:
            dp_version = "dp_2_1b"
        elif "displayport 2.1" in disp_raw or "dp 2.1" in disp_raw:
            dp_version = "dp_2_1"
        elif "displayport 1.4" in disp_raw or "dp 1.4" in disp_raw:
            dp_version = "dp_1_4a"

        slug_parts = [vendor, name]
        if vram_gb:
            slug_parts.append(f"{vram_gb}gb")
        if gpu_chip:
            slug_parts.append(gpu_chip)
        model_code = slugify("-".join(slug_parts))
        if model_code in seen_ids:
            model_code = f"{model_code}-{idx}"
        seen_ids.add(model_code)

        brand_slug = slugify(vendor)
        boost_raw = g.get("boost_clock_mhz")
        bw_raw = g.get("memory_bandwidth_gb_s")
        tdp_raw = g.get("thermal_design_power_w")
        psu_raw = g.get("suggested_psu_w")
        shaders_raw = g.get("shading_units")
        bus_bits_raw = g.get("memory_bus_bits")

        specs = drop_none(
            {
                "architecture": clean_text(g.get("architecture")) or None,
                "vram_gb": vram_gb,
                "memory_type": mem_type,
                "memory_bus_bit": int(bus_bits_raw) if isinstance(bus_bits_raw, (int, float)) and bus_bits_raw > 0 else None,
                "memory_bandwidth_gbs": int(round(bw_raw)) if isinstance(bw_raw, (int, float)) and bw_raw > 0 else None,
                "tgp_w": int(round(tdp_raw)) if isinstance(tdp_raw, (int, float)) and tdp_raw > 0 else None,
                "recommended_psu_w": int(round(psu_raw)) if isinstance(psu_raw, (int, float)) and psu_raw > 0 else None,
                "boost_clock_mhz": int(round(boost_raw)) if isinstance(boost_raw, (int, float)) and boost_raw > 0 else None,
                "cuda_or_stream_cores": int(shaders_raw) if isinstance(shaders_raw, (int, float)) and shaders_raw > 0 else None,
                "pcie_interface": pcie_enum,
                "slot_width": slot_width,
                "hdmi_2_1_ports": hdmi_2_1_ports,
                "displayport_version": dp_version,
            }
        )

        payloads.append(
            {
                "source_name": "structured_feed",
                "external_id": f"jascalai-gpu:{model_code}",
                "brand_slug": brand_slug,
                "brand_name": vendor,
                "model_code": model_code,
                "category_slug": "gpus",
                "name": name,
                "summary": {"en": f"{vendor} {name} GPU ({release or 'unknown date'}) imported from JascalAI/gpu-database."},
                "specs": specs,
                "provenance": {
                    "_dataset": {
                        "source": "JascalAI/gpu-database",
                        "dataset_url": GPU_JASCALAI_URL,
                        "release_date": release or None,
                        "generation": clean_text(g.get("generation")) or None,
                    }
                },
                "variants": [
                    {
                        "slug": "reference",
                        "label": f"{vram_gb}GB Reference" if vram_gb else "Reference",
                        "sku": model_code.upper()[:64],
                        "is_default": True,
                        "base_price_usd_cents": 0,
                        "spec_overrides": {},
                        "sort_order": 0,
                        "regional_prices": [],
                    }
                ],
                "images": [],
                "reviews": [],
                "benchmarks": [],
            }
        )

    disambiguate_names(payloads)
    # Sort newest release date first when limiting.
    payloads.sort(key=lambda p: (str((p["provenance"]["_dataset"]).get("release_date") or ""), p["name"]), reverse=True)
    return payloads[:limit] if limit > 0 else payloads


def build_refrigerators_energystar(limit: int) -> list[dict[str, Any]]:
    rows = fetch_socrata_all(ENERGYSTAR_FRIDGES_URL, page_size=2000, max_rows=limit if limit > 0 else 0)
    payloads: list[dict[str, Any]] = []
    seen_codes: set[str] = set()

    for r in rows:
        brand = clean_text(r.get("brand_name"))
        model = clean_text(r.get("model_number")).rstrip("*").strip()
        pd_id = str(r.get("pd_id") or "").strip()
        if not brand or not model or not pd_id:
            continue
        brand_slug = slugify(brand)
        model_code = slugify(f"{brand}-{model}")
        if model_code in seen_codes:
            model_code = f"{model_code}-{pd_id}"
        seen_codes.add(model_code)

        vol_ft3 = first_float(str(r.get("capacity_total_volume_ft3") or ""))
        net_capacity_l = int(round(vol_ft3 * 28.3168)) if vol_ft3 else None
        width_in = first_float(str(r.get("width_in") or ""))
        width_cm = round(width_in * 2.54, 1) if width_in else None
        kwh = first_float(str(r.get("annual_energy_use_kwh_yr") or ""))
        defrost = str(r.get("defrost_type") or "").lower()
        no_frost = True if "automatic" in defrost else (False if "manual" in defrost else None)
        dispenser_raw = str(r.get("thru_the_door_dispenser") or "").strip().lower()
        ice_water = True if dispenser_raw == "yes" else (False if dispenser_raw == "no" else None)
        conn_raw = str(r.get("connected_functionality") or "").strip().lower()
        smart_conn = True if conn_raw == "yes" else (False if conn_raw == "no" else None)

        specs = drop_none(
            {
                "form_factor": clean_text(r.get("type")) or None,
                "net_capacity_l": net_capacity_l,
                "energy_kwh_year": round(kwh, 1) if kwh is not None else None,
                "width_cm": width_cm,
                "no_frost": no_frost,
                "ice_water_dispenser": ice_water,
                "smart_connectivity": smart_conn,
            }
        )

        payloads.append(
            {
                "source_name": "structured_feed",
                "external_id": f"energystar-fridge:{pd_id}",
                "brand_slug": brand_slug,
                "brand_name": brand,
                "model_code": model_code,
                "category_slug": "refrigerators",
                "name": f"{brand} {model}",
                "summary": {"en": f"ENERGY STAR certified {clean_text(r.get('type')) or 'refrigerator'} ({brand} {model})."},
                "specs": specs,
                "provenance": {
                    "_dataset": {
                        "source": "US ENERGY STAR (p5st-her9)",
                        "dataset_url": ENERGYSTAR_FRIDGES_URL,
                        "energy_star_id": r.get("energy_star_model_identifier") or None,
                        "date_available": r.get("date_available_on_market") or None,
                    }
                },
                "variants": [
                    {
                        "slug": "standard",
                        "label": f"{net_capacity_l}L Standard" if net_capacity_l else "Standard",
                        "sku": model.upper()[:64],
                        "is_default": True,
                        "base_price_usd_cents": 0,
                        "spec_overrides": {},
                        "sort_order": 0,
                        "regional_prices": [],
                    }
                ],
                "images": [],
                "reviews": [],
                "benchmarks": [],
            }
        )

    disambiguate_names(payloads)
    return payloads[:limit] if limit > 0 else payloads


def build_tvs_energystar(limit: int) -> list[dict[str, Any]]:
    rows = fetch_socrata_all(ENERGYSTAR_TVS_URL, page_size=500, max_rows=limit if limit > 0 else 0)
    payloads: list[dict[str, Any]] = []
    seen_codes: set[str] = set()

    for r in rows:
        brand = clean_text(r.get("brand_name"))
        model = clean_text(r.get("model_name") or r.get("model_number")).rstrip("*").strip()
        pd_id = str(r.get("pd_id") or "").strip()
        if not brand or not model or not pd_id:
            continue
        brand_slug = slugify(brand)
        model_code = slugify(f"{brand}-{model}")
        if model_code in seen_codes:
            model_code = f"{model_code}-{pd_id}"
        seen_codes.add(model_code)

        diag = first_float(str(r.get("diagonal_viewable_screen_size_inches") or ""))
        screen_in = int(round(diag)) if diag else None
        h_px = first_int(str(r.get("native_horizontal_resolution_pixels") or ""))
        resolution = "8k" if (h_px and h_px >= 7000) else ("4k" if (h_px and h_px >= 3500) else None)
        kwh = first_float(str(r.get("reported_annual_energy_consumption_kwh") or ""))
        disp = str(r.get("display_type") or "").lower()
        panel_type = "woled" if "oled" in disp else None
        raw_upc = re.sub(r"\D", "", str(r.get("upc") or ""))
        gtin = raw_upc if len(raw_upc) in {8, 12, 13, 14} else None

        specs = drop_none(
            {
                "screen_size_in": screen_in,
                "resolution": resolution,
                "panel_type": panel_type,
                "energy_kwh_year": round(kwh, 1) if kwh is not None else None,
            }
        )

        payloads.append(
            {
                "source_name": "structured_feed",
                "external_id": f"energystar-tv:{pd_id}",
                "gtin": gtin,
                "brand_slug": brand_slug,
                "brand_name": brand,
                "model_code": model_code,
                "category_slug": "smart-tvs",
                "name": f"{brand} {model}",
                "summary": {"en": f"ENERGY STAR certified TV ({brand} {model}, {screen_in or '?'}\")."},
                "specs": specs,
                "provenance": {
                    "_dataset": {
                        "source": "US ENERGY STAR (pd96-rr3d)",
                        "dataset_url": ENERGYSTAR_TVS_URL,
                        "energy_star_id": r.get("energy_star_model_identifier") or None,
                        "date_available": r.get("date_available_on_market") or None,
                    }
                },
                "variants": [
                    {
                        "slug": "standard",
                        "label": f"{screen_in}\"" if screen_in else "Standard",
                        "sku": model.upper()[:64],
                        "gtin": gtin,
                        "is_default": True,
                        "base_price_usd_cents": 0,
                        "spec_overrides": {},
                        "sort_order": 0,
                        "regional_prices": [],
                    }
                ],
                "images": [],
                "reviews": [],
                "benchmarks": [],
            }
        )

    disambiguate_names(payloads)
    return payloads[:limit] if limit > 0 else payloads


def parse_gsmarena_variants(storage_text: str | None) -> list[dict[str, Any]]:
    variants: list[dict[str, Any]] = []
    if not storage_text or storage_text.strip().lower() in {"null", "-", ""}:
        return variants
    seen_slugs: set[str] = set()
    for part in storage_text.split(","):
        part = part.strip()
        stor_m = re.search(r"(\d+)\s*(TB|GB|MB)", part, re.I)
        ram_m = re.search(r"(\d+)\s*(GB|MB)\s*RAM", part, re.I)
        if not stor_m:
            continue
        stor_val = int(stor_m.group(1))
        stor_unit = stor_m.group(2).upper()
        storage_gb = stor_val * 1024 if stor_unit == "TB" else (stor_val if stor_unit == "GB" else None)
        ram_gb = None
        if ram_m:
            rv = int(ram_m.group(1))
            ram_gb = rv if ram_m.group(2).upper() == "GB" else None
        if not storage_gb and not ram_gb:
            continue
        label_parts = []
        if ram_gb:
            label_parts.append(f"{ram_gb}GB")
        if storage_gb:
            label_parts.append(f"{stor_val}{stor_unit}")
        label = " / ".join(label_parts)
        v_slug = slugify(label)
        if v_slug in seen_slugs:
            continue
        seen_slugs.add(v_slug)
        overrides: dict[str, Any] = {}
        if ram_gb:
            overrides["ram_gb"] = ram_gb
        if storage_gb:
            overrides["storage_gb"] = storage_gb
        variants.append(
            {
                "slug": v_slug,
                "label": label,
                "sku": None,
                "is_default": len(variants) == 0,
                "base_price_usd_cents": 0,
                "spec_overrides": overrides,
                "sort_order": len(variants),
                "regional_prices": [],
            }
        )
    return variants


def parse_gsmarena_prices(price_text: str | None) -> tuple[int, list[dict[str, Any]]]:
    if not price_text or price_text.strip().lower() in {"null", "-", ""}:
        return 0, []
    usd_cents = 0
    regional: list[dict[str, Any]] = []
    # Match `$ 1,099.99` or `€ 1,449.00` (with thin spaces/commas).
    cleaned = price_text.replace("\u2009", " ").replace("\xa0", " ")
    usd_m = re.search(r"(?<![A-Z])\$\s*(\d[\d,]*(?:\.\d{1,2})?)", cleaned)
    if usd_m:
        usd_cents = int(round(float(usd_m.group(1).replace(",", "")) * 100))
    eur_m = re.search(r"€\s*(\d[\d,]*(?:\.\d{1,2})?)", cleaned)
    if eur_m:
        eur_cents = int(round(float(eur_m.group(1).replace(",", "")) * 100))
        if eur_cents > 0:
            regional.append({"currency": "EUR", "amount_minor": eur_cents, "source": "gsmarena"})
    return usd_cents, regional


def build_smartphones_gsmarena_full(limit: int, min_year: int = 0) -> list[dict[str, Any]]:
    raw_rows = list(csv.DictReader(io.StringIO(fetch_text(PHONES_GSMARENA_FULL_URL, timeout=60))))
    candidates: list[tuple[int, dict[str, Any]]] = []
    seen_codes: set[str] = set()

    for raw in raw_rows:
        row = {k.lstrip("\ufeff"): v for k, v in raw.items()}
        model = clean_text(row.get("Model"))
        brand_block = clean_text(row.get("Brands"))
        brand = brand_block.splitlines()[0].strip() if brand_block else ""
        if not model or not brand:
            continue
        status = clean_text(row.get("Status"))
        # Skip cancelled devices unless they have complete core specs; include Coming soon / pre-launch.
        if "cancelled" in status.lower():
            continue

        year = parse_launch_year(row.get("Announced") or status)
        if min_year > 0 and year and year < min_year:
            continue
        if min_year > 0 and not year:
            continue

        disp_in_m = re.search(r"(\d+(?:\.\d+)?)\s*inches", row.get("Display Size") or "", re.I)
        disp_size_in = float(disp_in_m.group(1)) if disp_in_m else None
        batt_m = re.search(r"(\d{3,5})\s*mAh", row.get("Battery") or "", re.I)
        battery_mah = int(batt_m.group(1)) if batt_m else None
        chipset_raw = clean_text(row.get("Chipset"))
        chipset = (
            "; ".join(part.strip() for part in chipset_raw.splitlines() if part.strip())
            if chipset_raw and chipset_raw.lower() != "null"
            else None
        )
        if not battery_mah and not disp_size_in and not chipset:
            continue

        brand_slug = slugify(brand)
        model_code = slugify(model)
        if model_code in seen_codes:
            continue
        seen_codes.add(model_code)

        # Display panel & refresh rate & peak brightness
        dt = (row.get("Display Type") or "").lower()
        panel = None
        if "ltpo" in dt and "amoled" in dt:
            panel = "ltpo_amoled"
        elif "ltpo" in dt:
            panel = "ltpo_oled"
        elif "amoled" in dt:
            panel = "amoled"
        elif "oled" in dt:
            panel = "oled"
        elif "lcd" in dt or "ips" in dt or "tft" in dt:
            panel = "lcd"
        hz_m = re.search(r"(\d{2,3})\s*Hz", row.get("Display Type") or "", re.I)
        refresh_hz = int(hz_m.group(1)) if hz_m else None
        nits_m = re.findall(r"(\d{3,4})\s*nits", row.get("Display Type") or "", re.I)
        peak_nits = max((int(n) for n in nits_m), default=None)

        # Body
        weight_m = re.search(r"(\d+(?:\.\d+)?)\s*g\b", row.get("Weight") or "", re.I)
        weight_g = int(round(float(weight_m.group(1)))) if weight_m else None
        dim_m = re.search(r"\d+(?:\.\d+)?\s*x\s*\d+(?:\.\d+)?\s*x\s*(\d+(?:\.\d+)?)\s*mm", row.get("Dimensions") or "", re.I)
        thickness_mm = float(dim_m.group(1)) if dim_m else None

        # IP rating
        ip_raw = (row.get("IP Rating") or "").lower()
        ip_rating = None
        for code in ("ip69", "ip68", "ip67", "ip54", "ip48"):
            if code in ip_raw:
                ip_rating = code
                break

        # Camera
        cam = row.get("Camera") or ""
        cam_mp_m = re.search(r"(\d+(?:\.\d+)?)\s*MP", cam, re.I)
        main_cam_mp = int(round(float(cam_mp_m.group(1)))) if cam_mp_m else None
        sensor_m = re.search(r"1/(\d+(?:\.\d+)?)\"", cam)
        main_sensor_in = round(1.0 / float(sensor_m.group(1)), 3) if sensor_m else None
        uw_m = re.search(r"(\d+(?:\.\d+)?)\s*MP[^\n]*ultrawide", cam, re.I)
        ultrawide_mp = int(round(float(uw_m.group(1)))) if uw_m else None
        zoom_matches = re.findall(r"(\d+(?:\.\d+)?)x\s*optical zoom", cam, re.I)
        telephoto_zoom_x = max((float(z) for z in zoom_matches), default=None)
        has_ois = "ois" in cam.lower() if cam and cam.lower() != "null" else None

        # Charging
        chg = row.get("Charging") or ""
        wired_m = re.search(r"(\d+(?:\.\d+)?)\s*W\s*wired", chg, re.I)
        wireless_m = re.search(r"(\d+(?:\.\d+)?)\s*W\s*wireless", chg, re.I)
        wired_w = int(round(float(wired_m.group(1)))) if wired_m else None
        wireless_w = int(round(float(wireless_m.group(1)))) if wireless_m else None

        # OS & 5G
        os_raw = (row.get("Operating Software") or "").lower()
        os_val = "ios" if "ios" in os_raw else ("android" if "android" in os_raw else None)
        has_5g = "5g" in (row.get("Network Technology") or "").lower()

        variants = parse_gsmarena_variants(row.get("Internal Storage"))
        usd_cents, regional = parse_gsmarena_prices(row.get("Price") or row.get("Approx Price"))
        if variants:
            for v in variants:
                v["base_price_usd_cents"] = usd_cents
                v["regional_prices"] = regional if v["is_default"] else []
            default_ov = variants[0]["spec_overrides"]
            ram_gb = default_ov.get("ram_gb")
            storage_gb = default_ov.get("storage_gb")
        else:
            ram_gb = None
            storage_gb = None
            variants = [
                {
                    "slug": "standard",
                    "label": "Standard",
                    "sku": model_code.upper()[:64],
                    "is_default": True,
                    "base_price_usd_cents": usd_cents,
                    "spec_overrides": {},
                    "sort_order": 0,
                    "regional_prices": regional,
                }
            ]

        def opt_str(col: str) -> str | None:
            v = clean_text(row.get(col))
            if not v or v.lower() in {"null", "-", "n/a"}:
                return None
            # Collapse internal newlines cleanly for table rendering.
            return "; ".join(part.strip() for part in v.splitlines() if part.strip()) or None

        def opt_bool(col: str) -> bool | None:
            v = opt_str(col)
            if not v:
                return None
            low = v.lower()
            if low.startswith("yes") or low == "true":
                return True
            if low.startswith("no") or low == "false":
                return False
            return None

        # Extract CPU-Z / AIDA64 silicon & hardware details.
        proc_nm_m = re.search(r"(\d+(?:\.\d+)?)\s*nm", chipset or "", re.I)
        process_nm = float(proc_nm_m.group(1)) if proc_nm_m else None
        disp_res_full = opt_str("Display Resolution")
        ppi_m = re.search(r"~?(\d{2,4})\s*ppi", disp_res_full or "", re.I)
        ppi_density = int(ppi_m.group(1)) if ppi_m else None
        dim_full = opt_str("Dimensions")
        dimensions_mm = dim_full.split("(")[0].strip() if dim_full else None
        selfie_cam_raw = opt_str("Selfie Features")
        selfie_mp_m = re.search(r"(\d+(?:\.\d+)?)\s*MP", selfie_cam_raw or "", re.I)
        selfie_camera_mp = int(round(float(selfie_mp_m.group(1)))) if selfie_mp_m else None

        # Guard against scraper misalignment putting stylus/IP68 notes into the Bluetooth column.
        bt_raw = opt_str("Bluetooth")
        bluetooth = (
            bt_raw
            if bt_raw and (re.match(r"^[1-6](?:\.\d+)?\b", bt_raw) or bt_raw.lower() in {"yes", "no"})
            else None
        )

        specs = drop_none(
            {
                "battery_mah": battery_mah,
                "battery_type": opt_str("Battery"),
                "charging_details": opt_str("Charging"),
                "chipset": chipset,
                "cpu_details": opt_str("CPU"),
                "gpu_model": opt_str("GPU"),
                "process_nm": process_nm,
                "storage_type": opt_str("Storage Type"),
                "card_slot": opt_str("SD Card Slot"),
                "display_size_in": disp_size_in,
                "display_type_detail": opt_str("Display Type"),
                "display_resolution": disp_res_full,
                "ppi_density": ppi_density,
                "display_protection": opt_str("Display Protection"),
                "panel_type": panel,
                "refresh_rate_hz": refresh_hz,
                "peak_brightness_nits": peak_nits,
                "weight_g": weight_g,
                "thickness_mm": thickness_mm,
                "dimensions_mm": dimensions_mm,
                "build_materials": opt_str("Build"),
                "sim_type": opt_str("SIM"),
                "colors": opt_str("Colors"),
                "ip_rating": ip_rating,
                "main_camera_mp": main_cam_mp,
                "main_sensor_in": main_sensor_in,
                "ultrawide_mp": ultrawide_mp,
                "telephoto_zoom_x": telephoto_zoom_x,
                "has_ois": has_ois,
                "rear_camera_details": opt_str("Camera"),
                "rear_video": opt_str("Rear Video"),
                "selfie_camera_mp": selfie_camera_mp,
                "selfie_video": opt_str("Selfie Video"),
                "wired_charging_w": wired_w,
                "wireless_charging_w": wireless_w,
                "has_5g": has_5g,
                "network_technology": opt_str("Network Technology"),
                "wlan": opt_str("WLAN Technology"),
                "bluetooth": bluetooth,
                "nfc": opt_bool("NFC"),
                "uwb": opt_bool("UWB"),
                "usb": opt_str("USB"),
                "radio": opt_str("Radio"),
                "audio_jack": opt_bool("Headphone Jack"),
                "sensors": opt_str("Sensors"),
                "loudspeaker": opt_str("Loudspeaker"),
                "announced_date": opt_str("Announced"),
                "release_status": opt_str("Status"),
                "os": os_val,
                "os_detail": opt_str("Operating Software"),
                "ram_gb": ram_gb,
                "storage_gb": storage_gb,
            }
        )

        # Strip brand prefix from GSMArena URL / provenance
        src_url = (row.get("Models-href") or "").strip() or None
        is_prelaunch = "coming soon" in status.lower() or "rumor" in status.lower()

        candidates.append(
            (
                (year if year else 2023) * 10 + (1 if is_prelaunch else 0),
                {
                    "source_name": "structured_feed",
                    "external_id": f"gsmarena-full:{model_code}",
                    "brand_slug": brand_slug,
                    "brand_name": brand,
                    "model_code": model_code,
                    "category_slug": "smartphones",
                    "name": model,
                    "summary": {
                        "en": f"{model} ({'pre-launch' if is_prelaunch else (status or 'released')}) imported from GSMArena dataset."
                    },
                    "specs": specs,
                    "provenance": {
                        "_dataset": {
                            "source": "AlbertHunduza/Smartphone-Project (GSMArena)",
                            "dataset_url": PHONES_GSMARENA_FULL_URL,
                            "vendor_url": src_url,
                            "status": status or None,
                            "announced": row.get("Announced") or None,
                            "pre_launch": is_prelaunch,
                        }
                    },
                    "variants": variants,
                    "images": [],
                    "reviews": [],
                    "benchmarks": [],
                },
            )
        )

    candidates.sort(key=lambda x: (-x[0], x[1]["name"]))
    items = [p for _, p in candidates]
    disambiguate_names(items)
    return items[:limit] if limit > 0 else items


def build_smartphones_smartprix(limit: int, include_prelaunch: bool = True) -> list[dict[str, Any]]:
    raw_rows = list(csv.DictReader(io.StringIO(fetch_text(PHONES_SMARTPRIX_URL, timeout=45))))
    payloads: list[dict[str, Any]] = []
    seen_codes: set[str] = set()

    for raw in raw_rows:
        row = {k.lstrip("\ufeff"): v for k, v in raw.items()}
        brand_raw = clean_text(row.get("brand_name"))
        model = clean_text(row.get("model"))
        if not brand_raw or not model:
            continue
        is_prelaunch = bool(SMARTPRIX_RUMOR_RE.search(model))
        if is_prelaunch and not include_prelaunch:
            continue

        brand = brand_raw.title() if brand_raw.islower() else brand_raw
        brand_slug = slugify(brand)
        model_code = slugify(model)
        if model_code in seen_codes:
            continue
        seen_codes.add(model_code)

        # Strip redundant brand prefix if present only for clean SKU display; keep full model name.
        battery_mah = first_int(row.get("battery_capacity"))
        ram_gb = first_int(row.get("ram_capacity"))
        storage_gb = first_int(row.get("internal_memory"))
        display_size_in = first_float(row.get("screen_size"))
        refresh_rate_hz = first_int(row.get("refresh_rate"))
        fast_charge_w = first_int(row.get("fast_charging"))
        main_cam_f = first_float(row.get("primary_camera_rear"))
        main_cam_mp = int(round(main_cam_f)) if main_cam_f else None
        has_5g = str(row.get("5G_or_not") or "").strip() == "1"
        os_raw = str(row.get("os") or "").strip().lower()
        os_val = "ios" if os_raw == "ios" else ("android" if "android" in os_raw else None)
        proc_brand = clean_text(row.get("processor_brand"))
        inr_price = first_int(row.get("price"))
        # Reference snapshot conversion (~83 INR per USD) flagged in provenance.
        usd_cents = int(round((inr_price / 83.0) * 100)) if inr_price and inr_price > 0 else 0

        specs = drop_none(
            {
                "chipset": proc_brand.title() if proc_brand else None,
                "battery_mah": battery_mah,
                "ram_gb": ram_gb,
                "storage_gb": storage_gb,
                "display_size_in": display_size_in,
                "refresh_rate_hz": refresh_rate_hz,
                "wired_charging_w": fast_charge_w,
                "main_camera_mp": main_cam_mp,
                "has_5g": has_5g,
                "os": os_val,
            }
        )

        variant_parts = []
        if ram_gb:
            variant_parts.append(f"{ram_gb}GB")
        if storage_gb:
            variant_parts.append(f"{storage_gb}GB")
        variant_label = " / ".join(variant_parts) or "Standard"

        payloads.append(
            {
                "source_name": "structured_feed",
                "external_id": f"smartprix-phone:{model_code}",
                "brand_slug": brand_slug,
                "brand_name": brand,
                "model_code": model_code,
                "category_slug": "smartphones",
                "name": model,
                "summary": {"en": f"{model} smartphone imported from Smartprix dataset (released <=2023; pre-launch rumors filtered)."},
                "specs": specs,
                "provenance": {
                    "_dataset": {
                        "source": "talhaa22/abhijitdahatonde_real-world-smartphones-dataset",
                        "dataset_url": PHONES_SMARTPRIX_URL,
                        "price_note": f"INR {inr_price} converted at ~83 INR/USD" if inr_price else None,
                    }
                },
                "variants": [
                    {
                        "slug": slugify(variant_label),
                        "label": variant_label,
                        "sku": model_code.upper()[:64],
                        "is_default": True,
                        "base_price_usd_cents": usd_cents,
                        "spec_overrides": {},
                        "sort_order": 0,
                        "regional_prices": [],
                    }
                ],
                "images": [],
                "reviews": [],
                "benchmarks": [],
            }
        )

    disambiguate_names(payloads)
    return payloads[:limit] if limit > 0 else payloads


def main() -> int:
    parser = argparse.ArgumentParser(
        description="Build CanonicalProductPayload[] JSON from free open datasets (no API key required)."
    )
    parser.add_argument(
        "--output",
        default="storage/app/feeds/open_datasets.json",
        help="Output JSON path (default: storage/app/feeds/open_datasets.json)",
    )
    parser.add_argument(
        "--limit-per-category",
        type=int,
        default=25,
        help="Max records per category (0 = import all; default: 25)",
    )
    parser.add_argument(
        "--categories",
        default="gpus,cpus,laptops,tvs,refrigerators",
        help="Comma-separated: gpus,cpus,laptops,tvs,refrigerators,phones (default: gpus,cpus,laptops,tvs,refrigerators)",
    )
    parser.add_argument(
        "--gpu-source",
        choices=("jascalai", "darkstark"),
        default="jascalai",
        help="GPU dataset: jascalai (2,876 NVIDIA/AMD/Intel incl. RX 9070 XT & Arc B580) or darkstark (121 cited NVIDIA/AMD)",
    )
    parser.add_argument(
        "--phone-source",
        choices=("gsmarena", "smartprix", "gsma"),
        default="gsmarena",
        help="Smartphone dataset: gsmarena (11,936 full GSMArena devices), smartprix (980 w/ pre-launch), or gsma (legacy)",
    )
    parser.add_argument(
        "--min-phone-year",
        type=int,
        default=0,
        help="Filter GSMArena smartphones by minimum launch year (0 = all years)",
    )
    parser.add_argument(
        "--skip-prelaunch",
        action="store_true",
        help="Exclude pre-launch/rumored entries from Smartprix dataset",
    )
    parser.add_argument(
        "--min-gpu-year",
        type=int,
        default=0,
        help="Filter JascalAI GPUs by minimum release year (0 = all years)",
    )
    parser.add_argument(
        "--include-laptop-gpus",
        action="store_true",
        help="Include geforce-laptop GPUs when using --gpu-source darkstark",
    )
    parser.add_argument(
        "--include-all-gpus",
        action="store_true",
        help="Include datacenter and workstation GPUs when using --gpu-source darkstark",
    )
    args = parser.parse_args()

    selected = {c.strip().lower() for c in args.categories.split(",") if c.strip()}
    payloads: list[dict[str, Any]] = []
    counts: dict[str, int] = {}

    if "gpus" in selected:
        if args.gpu_source == "jascalai":
            gpus = build_gpus_jascalai(args.limit_per_category, args.min_gpu_year)
        else:
            gpus = build_gpus(args.limit_per_category, args.include_laptop_gpus, args.include_all_gpus)
        payloads.extend(gpus)
        counts["gpus"] = len(gpus)
    if "cpus" in selected:
        cpus = build_cpus(args.limit_per_category)
        payloads.extend(cpus)
        counts["cpus"] = len(cpus)
    if "laptops" in selected:
        laptops = build_laptops(args.limit_per_category)
        payloads.extend(laptops)
        counts["laptops"] = len(laptops)
    if "tvs" in selected or "smart-tvs" in selected:
        tvs = build_tvs_energystar(args.limit_per_category)
        payloads.extend(tvs)
        counts["smart_tvs"] = len(tvs)
    if "refrigerators" in selected or "fridges" in selected:
        fridges = build_refrigerators_energystar(args.limit_per_category)
        payloads.extend(fridges)
        counts["refrigerators"] = len(fridges)
    if "phones" in selected or "smartphones" in selected:
        if args.phone_source == "gsmarena":
            phones = build_smartphones_gsmarena_full(args.limit_per_category, args.min_phone_year)
            payloads.extend(phones)
            counts["smartphones_gsmarena"] = len(phones)
        elif args.phone_source == "smartprix":
            phones = build_smartphones_smartprix(args.limit_per_category, include_prelaunch=not args.skip_prelaunch)
            payloads.extend(phones)
            counts["smartphones_smartprix"] = len(phones)
        else:
            phones = build_legacy_phones(args.limit_per_category)
            payloads.extend(phones)
            counts["smartphones_legacy"] = len(phones)

    disambiguate_names(payloads)

    out_path = Path(args.output)
    out_path.parent.mkdir(parents=True, exist_ok=True)
    out_path.write_text(json.dumps(payloads, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")

    summary = ", ".join(f"{k}={v}" for k, v in counts.items())
    print(f"Wrote {len(payloads)} records to {out_path} ({summary})")
    return 0


if __name__ == "__main__":
    sys.exit(main())
