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
CPU_AMD_URL = "https://raw.githubusercontent.com/felixsteinke/cpu-spec-dataset/main/dataset/amd-cpus.csv"
CPU_INTEL_URL = "https://raw.githubusercontent.com/felixsteinke/cpu-spec-dataset/main/dataset/intel-cpus.csv"
LAPTOPS_URL = "https://raw.githubusercontent.com/alexeygrigorev/datasets/master/laptops.csv"
PHONES_URL = "https://raw.githubusercontent.com/cigarplug/scrape-gsma/master/gsm.csv"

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


def main() -> int:
    parser = argparse.ArgumentParser(
        description="Build CanonicalProductPayload[] JSON from free GitHub datasets (no API key required)."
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
        default="gpus,cpus,laptops",
        help="Comma-separated list: gpus,cpus,laptops,phones (default: gpus,cpus,laptops)",
    )
    parser.add_argument(
        "--include-laptop-gpus",
        action="store_true",
        help="Include geforce-laptop GPUs from gpu-specs",
    )
    parser.add_argument(
        "--include-all-gpus",
        action="store_true",
        help="Include datacenter and workstation GPUs from gpu-specs",
    )
    args = parser.parse_args()

    selected = {c.strip().lower() for c in args.categories.split(",") if c.strip()}
    payloads: list[dict[str, Any]] = []
    counts: dict[str, int] = {}

    if "gpus" in selected:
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
    if "phones" in selected or "smartphones" in selected:
        phones = build_legacy_phones(args.limit_per_category)
        payloads.extend(phones)
        counts["smartphones_legacy"] = len(phones)

    out_path = Path(args.output)
    out_path.parent.mkdir(parents=True, exist_ok=True)
    out_path.write_text(json.dumps(payloads, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")

    summary = ", ".join(f"{k}={v}" for k, v in counts.items())
    print(f"Wrote {len(payloads)} records to {out_path} ({summary})")
    return 0


if __name__ == "__main__":
    sys.exit(main())
