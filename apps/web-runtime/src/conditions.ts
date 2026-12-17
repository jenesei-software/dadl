import type { RecordJson, ViewConditionModel } from "./model";

export type ConditionContext = Record<string, unknown>;

export function recordContext(
  record?: RecordJson | null,
  draft?: Record<string, unknown>,
): ConditionContext {
  return {
    ...(record?.fields ?? {}),
    ...(record?.computed ?? {}),
    ...(draft ?? {}),
  };
}

function isNullish(value: unknown): boolean {
  return value === null || value === undefined;
}

function numericValue(value: unknown): number | null {
  if (typeof value === "number" && Number.isFinite(value)) {
    return value;
  }
  if (typeof value === "string" && /^-?\d+(?:\.\d+)?$/.test(value.trim())) {
    const parsed = Number(value);
    return Number.isFinite(parsed) ? parsed : null;
  }
  return null;
}

function valuesEqual(left: unknown, right: unknown): boolean {
  if (isNullish(left) || isNullish(right)) {
    return isNullish(left) && isNullish(right);
  }
  const leftNumber = numericValue(left);
  const rightNumber = numericValue(right);
  if (leftNumber !== null && rightNumber !== null) {
    return leftNumber === rightNumber;
  }
  return left === right;
}

function orderValues(left: unknown, right: unknown): number | null {
  const leftNumber = numericValue(left);
  const rightNumber = numericValue(right);
  if (leftNumber !== null && rightNumber !== null) {
    return leftNumber === rightNumber ? 0 : leftNumber < rightNumber ? -1 : 1;
  }
  if (typeof left === "string" && typeof right === "string") {
    return left === right ? 0 : left < right ? -1 : 1;
  }
  return null;
}

export function evaluateCondition(
  condition: ViewConditionModel | undefined | null,
  context: ConditionContext,
): boolean {
  if (!condition) {
    return true;
  }
  const value = context[condition.field];
  switch (condition.op) {
    case "eq":
      return valuesEqual(value, condition.value);
    case "ne":
      return !valuesEqual(value, condition.value);
    case "in": {
      const candidates = Array.isArray(condition.value)
        ? condition.value
        : [condition.value];
      return candidates.some((candidate) => valuesEqual(value, candidate));
    }
    case "isnull": {
      const wantsNull =
        condition.value === undefined ? true : Boolean(condition.value);
      return wantsNull ? isNullish(value) : !isNullish(value);
    }
    case "lt":
    case "lte":
    case "gt":
    case "gte": {
      if (isNullish(value) || isNullish(condition.value)) {
        return false;
      }
      const ordering = orderValues(value, condition.value);
      if (ordering === null) {
        return false;
      }
      if (condition.op === "lt") return ordering < 0;
      if (condition.op === "lte") return ordering <= 0;
      if (condition.op === "gt") return ordering > 0;
      return ordering >= 0;
    }
    default:
      return true;
  }
}
