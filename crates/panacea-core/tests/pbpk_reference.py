#!/usr/bin/env python3
"""Regenerate the public PK comparison fixtures independently of Rust and Horae."""

import argparse
from decimal import Decimal as D, localcontext
from pathlib import Path

FIXTURES = Path(__file__).resolve().parent / "fixtures" / "pbpk"
CHECKPOINTS = (D(".25"), D(".5"), D(1), D(2))
GRIDS = (8, 16, 32)
ZERO = D(0)


def inputs():
    rows = (FIXTURES / "cases.tsv").read_text().splitlines()
    fields = rows[0].split()[1:]
    for row in rows[1:]:
        name, *values = row.split()
        yield name, dict(zip(fields, map(D, values), strict=True))


def initial(p):
    """Independent coordinates: depot, concentrations, loss amounts and AUCs."""
    return [
        p["D0"],
        p["P0"] / p["Vp"],
        p["B0"] / p["Vb"],
        p["M0"] / p["Vm"],
        ZERO, ZERO, ZERO, ZERO, ZERO,
    ]


def derivative(p, state):
    depot, plasma, brain, metabolite, *_ = state
    cp = p["fp"] * plasma
    cb = p["fb"] * brain
    cm = p["fm"] * metabolite
    absorption = p["ka"] * depot
    removal = p["ke"] * plasma * p["Vp"]
    clearance = p["km"] * metabolite * p["Vm"]
    transfer = p["PS"] * (cp - cb)
    if p["Q"]:
        effective_half = p["Km"] * (1 + p["I"] / p["Ki"])
        transfer -= p["Q"] * cb / (effective_half + cb)
    return [
        -absorption,
        (absorption - removal - transfer) / p["Vp"],
        transfer / p["Vb"],
        (p["yield"] * removal - clearance) / p["Vm"],
        (1 - p["yield"]) * removal,
        clearance,
        cp, cb, cm,
    ]


def projected(p, state):
    d, cp, cb, cm, loss, w, up, ub, um = state
    return d, cp * p["Vp"], loss / (1 - p["yield"]), up, cb * p["Vb"], ub, cm * p["Vm"], w, um


def scaled_add(state, rate, weight):
    return [value + weight * slope for value, slope in zip(state, rate, strict=True)]


def linear_reference(p, time):
    """Apply the convergent exponential series to the independent linear system."""
    values = initial(p)
    term = values
    for degree in range(1, 113):
        term = [time * rate / degree for rate in derivative(p, term)]
        values = scaled_add(values, term, D(1))
    return projected(p, values)


def barrier_reference(p, time):
    """Invert the time primitive of the isolated one-variable nonlinear barrier."""
    total = p["P0"] + p["B0"]
    initial_brain = p["B0"]
    plasma_scale = p["fp"] / p["Vp"]
    brain_scale = p["fb"] / p["Vb"]
    linear = p["PS"] * (plasma_scale + brain_scale)
    inflow = p["PS"] * plasma_scale * total
    capacity = p["Q"]
    half = p["Km"] * (1 + p["I"] / p["Ki"]) / brain_scale
    middle = inflow - linear * half - capacity
    radical = (middle * middle + 4 * linear * inflow * half).sqrt()
    equilibrium = (middle + radical) / (2 * linear)
    negative_root = (middle - radical) / (2 * linear)
    positive_weight = (half + equilibrium) / (linear * (equilibrium - negative_root))
    negative_weight = (half + negative_root) / (linear * (equilibrium - negative_root))

    def logarithms(brain):
        return (
            ((equilibrium - initial_brain) / (equilibrium - brain)).ln(),
            ((brain - negative_root) / (initial_brain - negative_root)).ln(),
        )

    lower, upper = ZERO, D(1)
    for _ in range(220):
        point = (lower + upper) / 2
        brain = initial_brain + point * (equilibrium - initial_brain)
        first, second = logarithms(brain)
        elapsed = positive_weight * first + negative_weight * second
        if elapsed < time:
            lower = point
        else:
            upper = point
    point = (lower + upper) / 2
    brain = initial_brain + point * (equilibrium - initial_brain)
    first, second = logarithms(brain)
    brain_integral = (
        equilibrium * positive_weight * first
        + negative_root * negative_weight * second
        - (brain - initial_brain) / linear
    )
    return (
        ZERO, total - brain, ZERO, plasma_scale * (total * time - brain_integral),
        brain, brain_scale * brain_integral, ZERO, ZERO, ZERO,
    )


def rk4(p, state, step):
    """Independent concentration-state discrete oracle for truncation comparisons."""
    start = derivative(p, state)
    middle = derivative(p, scaled_add(state, start, step / 2))
    late = derivative(p, scaled_add(state, middle, step / 2))
    end = derivative(p, scaled_add(state, late, step))
    return [
        value + step * (first + 2 * mid + 2 * last + final) / 6
        for value, first, mid, last, final in zip(state, start, middle, late, end, strict=True)
    ]


def render(precision):
    with localcontext() as context:
        context.prec = precision
        lines = ["case steps_per_second time D P R Up B Ub M W Um"]

        def add(name, grid, time, values):
            encoded = " ".join(format(value, ".16e") if value else "0" for value in values)
            lines.append(f"{name} {grid} {time} {encoded}")

        for name, p in inputs():
            reference = barrier_reference if p["Q"] else linear_reference
            for time in CHECKPOINTS:
                add(name, 0, time, reference(p, time))
            for grid in GRIDS:
                state = initial(p)
                step = 1 / D(grid)
                tick = 0
                for time in CHECKPOINTS:
                    target = int(time * grid)
                    while tick < target:
                        state = rk4(p, state, step)
                        tick += 1
                    add(name, grid, time, projected(p, state))
        return "\n".join(lines) + "\n"


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true")
    args = parser.parse_args()
    path = FIXTURES / "trajectories.tsv"
    reference = render(70)
    if reference != render(90):
        raise SystemExit("PBPK reference disagrees between Decimal precisions")
    if args.check:
        if path.read_text() != reference:
            raise SystemExit("stale PBPK trajectories: regenerate with pbpk_reference.py")
    else:
        path.write_text(reference)


if __name__ == "__main__":
    main()
