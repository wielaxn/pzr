-- load-order marker for the oracle probe; records its own name and returns.
PzrOrderLog = PzrOrderLog or {}
PzrOrderLog[#PzrOrderLog + 1] = "V:PzrOrder/dm/inner"
return "V:PzrOrder/dm/inner"
