-- load-order marker for the oracle probe; records its own name and returns.
PzrOrderLog = PzrOrderLog or {}
PzrOrderLog[#PzrOrderLog + 1] = "S:PzrOrder/s0"
return "S:PzrOrder/s0"
