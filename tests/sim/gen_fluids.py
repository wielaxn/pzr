#!/usr/bin/env python3
"""Writes tests/sim/cases/items/fluids.jsonl for the fluid rules (L) of spec/sim/items-containers.md."""
from gen_items import call, ref, case, n, write

FLUIDS = ["Water", "Bleach", "Petrol", "TaintedWater", "Beer", "Whiskey", "Cola", "Blood", "CowMilk", "Honey", "Coffee"]


def box(cap, name="c"):
    return [call("@FluidContainer", "CreateContainer", as_=name), call(name, "setCapacity", [cap])]


def get_fluid(name):
    return call("@Fluid", "Get", [name], as_="f_" + name)


def state(name="c"):
    return [call(name, fn, read=True) for fn in ("getAmount", "getFreeCapacity", "isFull", "isEmpty", "getCapacity")]


def cases():
    out = []
    for cap in (-1, 0, 0.01, 0.05, 0.2, 1, 2.5, 10, 100):
        out.append(case(f"items.fluid.capacity.{n(cap)}", "L1", box(cap) + state()))
    for cap, adds in ((1, [0.3]), (1, [0]), (1, [-0.5]), (1, [1]), (1, [1.5]), (1, [0.6, 0.6]), (1, [0.9995]), (1, [0.9999]), (1, [0.99995]),
                      (1, [0.3, 0.3, 0.3]), (0.05, [0.04]), (10, [3.3, 3.3, 3.3, 3.3]), (0.5, [0.1, 0.1, 0.1, 0.1, 0.1])):
        steps = box(cap) + [get_fluid("Water")]
        for a in adds:
            steps.append(call("c", "addFluid", [ref("f_Water"), a]))
        out.append(case(f"items.fluid.add.cap{n(cap)}." + "_".join(n(a) for a in adds), "L2", steps + state()))
    for removal in (-1, 0, 0.3, 0.5, 0.9999, 1, 5):
        steps = box(1) + [get_fluid("Water"), call("c", "addFluid", [ref("f_Water"), 0.5]), call("c", "removeFluid", [removal])]
        out.append(case(f"items.fluid.remove.{n(removal)}", "L3", steps + state()))
    for a in FLUIDS:
        for b in FLUIDS:
            steps = box(2) + [get_fluid(a), get_fluid(b), call("c", "addFluid", [ref("f_" + a), 0.5]), call("c", "canAddFluid", [ref("f_" + b)], read=True),
                              call("c", "addFluid", [ref("f_" + b), 0.5])] + state() + [call("c", "isMixture", read=True), call("c", "getPrimaryFluid", read=True)]
            out.append(case(f"items.fluid.blend.{a.lower()}.{b.lower()}", "L4", steps))
    for amounts in ((0.5, 0.25), (0.25, 0.5), (0.4, 0.4), (1, 0.5, 0.25), (0.3, 0.2, 0.1)):
        names = ["Water", "Beer", "Cola"][: len(amounts)]
        steps = box(5) + [get_fluid(f) for f in names]
        for f, a in zip(names, amounts):
            steps.append(call("c", "addFluid", [ref("f_" + f), a]))
        steps += state() + [call("c", "isMixture", read=True), call("c", "getPrimaryFluid", read=True), call("c", "getPrimaryFluidAmount", read=True)]
        for f in names:
            steps += [call("c", "getRatioForFluid", [ref("f_" + f)], read=True), call("c", "getSpecificFluidAmount", [ref("f_" + f)], read=True),
                      call("c", "contains", [ref("f_" + f)], read=True)]
        steps += [call("c", "getColor", as_="col"), call("col", "getR", read=True), call("col", "getG", read=True), call("col", "getB", read=True)]
        out.append(case("items.fluid.mix." + "_".join(n(a) for a in amounts), "L5", steps))
    cases_t = [(1, 0.5, 1, 0, 0.3), (1, 0.5, 1, 0, 5), (1, 0.5, 1, 0.8, 0.5), (1, 0.5, 1, 1, 0.2), (1, 0, 1, 0, 0.2), (1, 0.5, 0.2, 0, 1),
               (1, 0.5, 0.2, 0.19, 1), (2, 1, 0.5, 0.3, 1), (1, 0.05, 1, 0.5, 0.05), (1, 1, 10, 0, 1), (1, 0.3, 1, 0.5, 0)]
    for scap, samt, dcap, damt, amount in cases_t:
        steps = box(scap, "s") + box(dcap, "d") + [get_fluid("Water")]
        if samt:
            steps.append(call("s", "addFluid", [ref("f_Water"), samt]))
        if damt:
            steps.append(call("d", "addFluid", [ref("f_Water"), damt]))
        steps += [call("@FluidContainer", "CanTransfer", [ref("s"), ref("d")], read=True), call("@FluidContainer", "Transfer", [ref("s"), ref("d"), amount])]
        out.append(case(f"items.fluid.transfer.s{n(scap)}_{n(samt)}.d{n(dcap)}_{n(damt)}.x{n(amount)}", "L6", steps + state("s") + state("d")))
    for a, b in (("Water", "Beer"), ("Water", "Petrol"), ("Beer", "Whiskey"), ("Cola", "Bleach")):
        steps = box(2, "s") + box(2, "d") + [get_fluid(a), get_fluid(b), call("s", "addFluid", [ref("f_" + a), 1]), call("s", "addFluid", [ref("f_" + b), 0.5]) if False else call("s", "addFluid", [ref("f_" + a), 0]),
                                           call("d", "addFluid", [ref("f_" + b), 0.5]), call("@FluidContainer", "CanTransfer", [ref("s"), ref("d")], read=True),
                                           call("@FluidContainer", "Transfer", [ref("s"), ref("d"), 0.4])]
        out.append(case(f"items.fluid.transfer.mixed.{a.lower()}.{b.lower()}", "L6", steps + state("s") + state("d")))
    steps = box(1) + [call("c", "getPrimaryFluid", read=True)]
    out.append(case("items.fluid.transfer.self", "L6", box(1) + [get_fluid("Water"), call("c", "addFluid", [ref("f_Water"), 0.5]),
                                                                  call("@FluidContainer", "CanTransfer", [ref("c"), ref("c")], read=True)]))
    for newcap in (1, 0.8, 0.5, 0.4, 0.1, 0.05, 0):
        for amount in (0.8, 1):
            steps = box(1) + [get_fluid("Water"), call("c", "addFluid", [ref("f_Water"), amount]), call("c", "setCapacity", [newcap])]
            steps += state() + [call("c", "getSpecificFluidAmount", [ref("f_Water")], read=True), call("c", "getPrimaryFluidAmount", read=True)]
            out.append(case(f"items.fluid.shrink.a{n(amount)}.to{n(newcap)}", "L7", steps))
    for newcap in (0.8, 0.5, 0.1):
        for amount in (0.8, 1):
            steps = box(1) + [get_fluid("Water"), call("c", "addFluid", [ref("f_Water"), amount]), call("c", "getAmount"), call("c", "setCapacity", [newcap])]
            steps += state() + [call("c", "getSpecificFluidAmount", [ref("f_Water")], read=True), call("c", "getPrimaryFluidAmount", read=True)]
            out.append(case(f"items.fluid.shrinkread.a{n(amount)}.to{n(newcap)}", "L7", steps))
    for a in (0.9995, 0.9999, 0.99995):
        steps = box(1) + [get_fluid("Water"), call("c", "addFluid", [ref("f_Water"), a])] + state() + [
            call("c", "getSpecificFluidAmount", [ref("f_Water")], read=True), call("c", "getPrimaryFluidAmount", read=True)]
        out.append(case(f"items.fluid.nearfull.{n(a)}", "L2", steps))
    return write("fluids.jsonl", out)


if __name__ == "__main__":
    print("fluids", cases())
