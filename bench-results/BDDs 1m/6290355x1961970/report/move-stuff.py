import re
import xml.etree.ElementTree as ET

SVG_NS = "http://www.w3.org/2000/svg"
XLINK_NS = "http://www.w3.org/1999/xlink"
ET.register_namespace("", SVG_NS)
ET.register_namespace("xlink", XLINK_NS)

tree = ET.parse("violin.xml")
root = tree.getroot()
ns = {"svg": SVG_NS}
parent_map = {c: p for p in root.iter() for c in p}

# Exact geometry from violin.xml
OLD_X_MIN = 257.11
OLD_X_MAX = 1254.82
OLD_X_4 = 695.27  # 257.11 + 4 * 109.54

LEFT_TRIM = 185.0  # Crops empty space between "Number of threads" and y-labels
PLOT_SHIFT = OLD_X_4 - OLD_X_MIN  # 438.16 px (shifts x=4..9 to plot left edge)
TOTAL_SHIFT = LEFT_TRIM + PLOT_SHIFT  # 623.16 px

NEW_X_MIN = OLD_X_MIN - LEFT_TRIM  # 72.11
NEW_X_MAX = OLD_X_MAX - TOTAL_SHIFT  # 631.66
NEW_WIDTH = 1280.0 - TOTAL_SHIFT  # 656.84

root.set("viewBox", f"0 0 {NEW_WIDTH:.2f} 500")
if "width" in root.attrib:
    root.set("width", f"{NEW_WIDTH:.0f}")

for rect in root.findall("./svg:g[@id='gnuplot_canvas']/svg:rect", ns):
    if rect.get("width") == "1280":
        rect.set("width", f"{NEW_WIDTH:.2f}")


def get_all_text(el):
    return "".join(el.itertext()).strip()


def shift_points(s, dx):
    return re.sub(
        r"(-?[\d.]+),(-?[\d.]+)",
        lambda m: f"{float(m.group(1)) - dx:.2f},{m.group(2)}",
        s,
    )


def shift_abs_path_d(d, dx):
    tokens = re.findall(r"[MmLlHhVvCcSsQqTtAaZz]|-?[\d.]+(?:e[+-]?\d+)?", d)
    out = []
    cmd = ""
    i = 0
    while i < len(tokens):
        t = tokens[i]
        if t.isalpha():
            cmd = t
            out.append(t)
            i += 1
            continue
        if cmd in ("M", "L", "T"):
            out.append(f"{float(tokens[i]) - dx:.2f}")
            out.append(tokens[i + 1])
            i += 2
        elif cmd == "H":
            out.append(f"{float(tokens[i]) - dx:.2f}")
            i += 1
        elif cmd in ("S", "Q"):
            out.extend([f"{float(tokens[i]) - dx:.2f}", tokens[i + 1], f"{float(tokens[i + 2]) - dx:.2f}", tokens[i + 3]])
            i += 4
        elif cmd == "C":
            out.extend([
                f"{float(tokens[i]) - dx:.2f}", tokens[i + 1],
                f"{float(tokens[i + 2]) - dx:.2f}", tokens[i + 3],
                f"{float(tokens[i + 4]) - dx:.2f}", tokens[i + 5],
            ])
            i += 6
        elif cmd == "A":
            out.extend([tokens[i], tokens[i + 1], tokens[i + 2], tokens[i + 3], tokens[i + 4], f"{float(tokens[i + 5]) - dx:.2f}", tokens[i + 6]])
            i += 7
        else:
            out.append(t)
            i += 1
    return " ".join(out)


def shift_translate(el, dx):
    t = el.get("transform", "")
    if "translate(" in t:
        el.set(
            "transform",
            re.sub(
                r"translate\(\s*(-?[\d.]+)",
                lambda m: f"translate({float(m.group(1)) - dx:.2f}",
                t,
            ),
        )


def scale_font_sizes(el, scale):
    for node in el.iter():
        fs = node.get("font-size")
        if fs:
            m = re.match(r"([\d.]+)(.*)", fs)
            if m:
                node.set("font-size", f"{float(m.group(1)) * scale:.2f}{m.group(2)}")


# 1. Shift y-axis tick labels left by LEFT_TRIM
for g in root.findall(".//svg:g", ns):
    t = g.get("transform", "")
    if "rotate(" not in t and "translate(" in t:
        m = re.search(r"translate\(\s*([\d.]+)\s*,\s*([\d.]+)\s*\)", t)
        if m:
            tx, ty = float(m.group(1)), float(m.group(2))
            if tx < OLD_X_MIN - 2.0 and 50.0 < ty < 450.0:
                g.set("transform", f"translate({tx - LEFT_TRIM:.2f},{ty:.2f})")

# 2. Remove x-axis tick labels 0..3 and shift 4..9
for g in list(root.findall(".//svg:g", ns)):
    t = g.get("transform", "")
    m = re.search(r"translate\(\s*([\d.]+)\s*,\s*([\d.]+)\s*\)", t)
    if m:
        tx, ty = float(m.group(1)), float(m.group(2))
        if abs(ty - 464.30) < 3.0:
            label = get_all_text(g)
            if label in {"0", "1", "2", "3"}:
                parent_map[g].remove(g)
            elif label in {"4", "5", "6", "7", "8", "9"}:
                g.set("transform", f"translate({tx - TOTAL_SHIFT:.2f},{ty:.2f})")

# 3. Re-center top graph title and bottom x-axis title (auto-scaling title if wider than canvas)
for g in root.findall(".//svg:g", ns):
    t = g.get("transform", "")
    m = re.search(r"translate\(\s*([\d.]+)\s*,\s*([\d.]+)\s*\)", t)
    if not m:
        continue
    tx, ty = float(m.group(1)), float(m.group(2))
    txt = get_all_text(g)
    if not txt:
        continue

    if ty < 52.0 and tx > 100.0:
        fs_str = g.get("font-size", "12")
        fs_m = re.match(r"([\d.]+)", fs_str)
        fs = float(fs_m.group(1)) if fs_m else 12.0
        est_width = len(txt) * fs * 0.56
        plot_center = (NEW_X_MIN + NEW_X_MAX) / 2.0
        target_x = NEW_WIDTH / 2.0 if est_width > (NEW_X_MAX - NEW_X_MIN) else plot_center
        g.set("transform", f"translate({target_x:.2f},{ty:.2f})")
        if est_width > NEW_WIDTH - 24.0:
            scale_font_sizes(g, (NEW_WIDTH - 24.0) / est_width)

    elif ty > 470.0:
        plot_center = (NEW_X_MIN + NEW_X_MAX) / 2.0
        g.set("transform", f"translate({plot_center:.2f},{ty:.2f})")

# 4. Shift all plot data, median/box markers, and legend inside gnuplot_plot_*
plot_elements = set()
for g in root.findall(".//svg:g", ns):
    if g.get("id", "").startswith("gnuplot_plot_"):
        for el in g.iter():
            plot_elements.add(el)
            if el.get("points"):
                el.set("points", shift_points(el.get("points"), TOTAL_SHIFT))
            if el.get("d"):
                el.set("d", shift_abs_path_d(el.get("d"), TOTAL_SHIFT))
            if el.get("transform"):
                shift_translate(el, TOTAL_SHIFT)
            for attr in ("x", "cx"):
                if el.get(attr) is not None:
                    el.set(attr, f"{float(el.get(attr)) - TOTAL_SHIFT:.2f}")

# 5. Update plot border, y-ticks, horizontal gridlines, and vertical x-ticks/gridlines
for path in list(root.findall(".//svg:path", ns)):
    if path in plot_elements:
        continue
    d = path.get("d", "").strip()
    if not d:
        continue

    if "257.11,54.01" in d and "1254.82" in d:
        path.set(
            "d",
            f"M{NEW_X_MIN:.2f},54.01 L{NEW_X_MIN:.2f},442.40 L{NEW_X_MAX:.2f},442.40 L{NEW_X_MAX:.2f},54.01 L{NEW_X_MIN:.2f},54.01 Z",
        )
        continue

    coords = re.findall(r"[ML]\s*([\d.]+),([\d.]+)", d)
    if not coords:
        continue
    xs = [float(x) for x, _ in coords]
    ys = [float(y) for _, y in coords]

    if max(xs) - min(xs) < 0.05:
        if xs[0] < OLD_X_4 - 1.0:
            parent_map[path].remove(path)
        else:
            path.set("d", shift_abs_path_d(d, TOTAL_SHIFT))
        continue

    if max(ys) - min(ys) < 0.05 and len(xs) == 2:
        x1, x2 = xs
        y1 = ys[0]
        if abs(x1 - OLD_X_MIN) < 1.0 and abs(x2 - OLD_X_MAX) < 1.0:
            path.set("d", f"M{NEW_X_MIN:.2f},{y1:.2f} L{NEW_X_MAX:.2f},{y1:.2f}")
        elif abs(x1 - OLD_X_MIN) < 1.0:
            path.set("d", f"M{NEW_X_MIN:.2f},{y1:.2f} L{NEW_X_MIN + (x2 - x1):.2f},{y1:.2f}")
        elif abs(x2 - OLD_X_MAX) < 1.0:
            path.set("d", f"M{NEW_X_MAX - (x2 - x1):.2f},{y1:.2f} L{NEW_X_MAX:.2f},{y1:.2f}")

tree.write("violin-edited.svg", encoding="utf-8", xml_declaration=True)

