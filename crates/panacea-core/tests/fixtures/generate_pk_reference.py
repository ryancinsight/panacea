"""Generate one-compartment fixtures with a Decimal oracle and IEEE rounding."""
from decimal import Decimal, localcontext
from pathlib import Path
from random import Random
import struct


def ieee_bits(value, fraction_bits, exponent_bits):
    """Round nonnegative Decimal data directly, including subnormal ties."""
    if not value:
        return 0
    numerator, denominator = value.as_integer_ratio()
    leading = numerator.bit_length() - denominator.bit_length()
    below_power = (numerator < denominator << leading if leading >= 0
                   else numerator << -leading < denominator)
    leading -= below_power
    bias = (1 << (exponent_bits - 1)) - 1
    lattice = max(leading, 1 - bias) - fraction_bits
    if lattice < 0:
        numerator <<= -lattice
    else:
        denominator <<= lattice
    integer, remainder = divmod(numerator, denominator)
    doubled = 2 * remainder
    integer += doubled > denominator or (doubled == denominator and integer & 1)
    significand_bits = fraction_bits + 1
    if integer == 1 << significand_bits:
        integer >>= 1
        lattice += 1
    if integer < 1 << fraction_bits:
        return integer
    encoded_exponent = lattice + fraction_bits + bias
    if encoded_exponent >= (1 << exponent_bits) - 1:
        return ((1 << exponent_bits) - 1) << fraction_bits
    return (encoded_exponent << fraction_bits) | (integer ^ (1 << fraction_bits))


def fixtures(fraction_bits, exponent_bits, unpack):
    """Use deterministic dyadics whose intended region follows their exponents."""
    rng = Random(302)
    bias = (1 << (exponent_bits - 1)) - 1
    quantum = Decimal(2) ** (1 - bias - fraction_bits)
    normal_minimum = Decimal(2) ** (1 - bias)
    maximum = Decimal(2) ** bias * (2 - Decimal(2) ** -fraction_bits)
    one = Decimal(1)
    two = Decimal(2)
    half = one / two

    for values in [
        (one, 3 * quantum, half, one),
        (3 * quantum, quantum, one, two),
        (3 * quantum, quantum, Decimal(0), two),
        (quantum, one, Decimal(0), two),
        (maximum, maximum, Decimal(0), half),
        (maximum, maximum, two, half),
        (one, quantum, quantum, one),
        (maximum, quantum, half, maximum),
        (one, normal_minimum - quantum, one, two),
        (one, normal_minimum, one, two),
    ]:
        yield "exact", values

    for values in [
        (Decimal(8), half, one, Decimal(4)),
        (one, one, Decimal(4), Decimal(3)),
        (Decimal(7), Decimal("0.125"), Decimal("0.125"), half),
        (Decimal("0.75"), Decimal("0.0625"), two, Decimal(6)),
    ]:
        yield "ordinary", values

    # At late times the exponential alone may be subnormal or zero even
    # though rescaling the amount or concentration yields a normal value.
    ln_two = two.ln()
    decay_boundary = (bias - 1) * ln_two
    decay_zero = (bias + fraction_bits) * ln_two
    ratio_boundary = (2 * bias + fraction_bits - 1) * ln_two
    for values in [
        (maximum, one, decay_boundary - half, Decimal("1.25")),
        (maximum, one, decay_boundary + half, Decimal("1.25")),
        (maximum, one, decay_zero - half, Decimal("1.25")),
        (maximum, one, decay_zero + half, Decimal("1.25")),
        (maximum, Decimal("1.1"), (decay_zero + two) / Decimal("1.1"), two),
        (maximum, Decimal("0.7"), (decay_zero + two) / Decimal("0.7"), two),
        (maximum, one, decay_zero + half, quantum),
        (maximum, one, ratio_boundary, quantum),
        (maximum, one, decay_boundary + half, quantum),
        (normal_minimum, one, Decimal("0.5"), 3 * quantum),
        (7 * quantum, one, Decimal("0.2"), 3 * quantum),
        (normal_minimum, one, Decimal("0.5"), Decimal("1.25")),
        (quantum, one, ln_two - Decimal("0.01"), quantum),
        (quantum, one, ln_two + Decimal("0.01"), quantum),
        (maximum, one, (3 * bias + 2 * fraction_bits) * ln_two, quantum),
    ]:
        yield "scaled", values

    yield "exact", (maximum, one, Decimal(4096), quantum)

    # The wider decimal evaluation uses the exact product of the decoded
    # rate and time. Native multiplication usually rounds these products
    # even though the exponential and both reported values remain normal.
    half_life = ieee_bits(ln_two, fraction_bits, exponent_bits)
    for label in (half_life - 1, half_life, half_life + 1):
        yield "ordinary", (Decimal(7), one, unpack(label), Decimal(3))
    for fraction in (Decimal("0.5"), Decimal("0.75"), Decimal("0.875")):
        for rate in (Decimal("0.7"), Decimal("1.1"), Decimal("2.3")):
            yield "ordinary", (Decimal(7), rate, fraction * decay_boundary / rate, Decimal(3))
    regular_rng = Random(403)
    for _ in range(32):
        rate = Decimal(regular_rng.randrange(71, 511)) / 113
        elapsed = Decimal(regular_rng.randrange(1, 128)) * decay_boundary / (128 * rate)
        yield "ordinary", (Decimal(7), rate, elapsed, Decimal(3))

    for _ in range(32):
        significand = Decimal(rng.randrange(1 << fraction_bits, 2 << fraction_bits))
        amount = significand * Decimal(2) ** (
            rng.randrange(1 - bias, bias + 1) - fraction_bits
        )
        rate = rng.randrange(1, 1 << fraction_bits) * quantum
        elapsed = Decimal(rng.randrange(1, 256)) / 256
        volume = unpack(ieee_bits(amount, fraction_bits, exponent_bits))
        yield "exact", (amount, rate, elapsed, volume)

    for _ in range(8):
        amount = rng.randrange(1, 1 << fraction_bits) * quantum
        volume = Decimal(rng.randrange(128, 256)) / 128
        yield "exact", (amount, quantum, half, volume)


def rows():
    with localcontext() as context:
        # The least binary64 quantum squared is above 10^-647. This
        # precision retains its correction even for the smallest products.
        context.prec = 1800
        for label, fraction_bits, exponent_bits, pattern, size in (
            ("binary32", 23, 8, ">f", 4),
            ("binary64", 52, 11, ">d", 8),
        ):
            def encode(value):
                return ieee_bits(value, fraction_bits, exponent_bits)

            def decode(bits):
                native = struct.unpack(pattern, bits.to_bytes(size, "big"))[0]
                return Decimal.from_float(native)

            for mode, values in fixtures(fraction_bits, exponent_bits, decode):
                inputs = tuple(map(encode, values))
                a, k, t, v = map(decode, inputs)
                x = k * t
                # At x >= 4096, even MAX/δ times exp(-x) is below δ/2.
                decay = Decimal(0) if x >= 4096 else (-x).exp()
                remaining = a * decay
                eliminated = a * (1 - decay)
                concentration = remaining / v
                outputs = tuple(map(encode, (remaining, eliminated, concentration)))
                bits = " ".join(f"{word:x}" for word in inputs + outputs)
                yield f"{label} {mode} {bits}"


if __name__ == "__main__":
    path = Path(__file__).with_name("pk_reference.txt")
    path.write_text("# format mode amount rate time volume remaining eliminated concentration\n"
                    + "\n".join(rows()) + "\n", encoding="ascii")
