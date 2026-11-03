-- load-order marker for the oracle probe; records its own name and returns.
PzrOrderLog = PzrOrderLog or {}
PzrOrderLog[#PzrOrderLog + 1] = "S:PzrOrder/S1"
return "S:PzrOrder/S1"
