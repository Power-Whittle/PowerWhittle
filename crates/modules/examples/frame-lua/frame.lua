-- Frame Selection, written as a plain Lua script: PowerWhittle calls run(request) with the
-- tool, its form settings and the selected vectors (millimetres), and draws what it returns.
-- It runs in PowerWhittle's own sandbox: no files, programs or network.

-- The smallest box round every point the selected vectors pass through.
local function bounds(paths)
  local lo, hi
  local function take(p)
    if not lo then
      lo, hi = { p[1], p[2] }, { p[1], p[2] }
    else
      lo[1], lo[2] = math.min(lo[1], p[1]), math.min(lo[2], p[2])
      hi[1], hi[2] = math.max(hi[1], p[1]), math.max(hi[2], p[2])
    end
  end
  for _, path in ipairs(paths) do
    take(path.start)
    for _, segment in ipairs(path.segments) do
      take(segment.to)
    end
  end
  return lo, hi
end

-- A closed rectangle from corner lo to corner hi, as PowerWhittle keeps a path.
local function rectangle(lo, hi)
  return {
    start = { lo[1], lo[2] },
    segments = {
      { kind = "line", to = { hi[1], lo[2] } },
      { kind = "line", to = { hi[1], hi[2] } },
      { kind = "line", to = { lo[1], hi[2] } },
      { kind = "line", to = { lo[1], lo[2] } },
    },
    closed = true,
  }
end

function run(request)
  if request.tool ~= "frame" then
    error("This module has no tool called " .. request.tool .. ".", 0)
  end
  local lo, hi = bounds(request.selection)
  if not lo then
    error("Select the vectors to frame first.", 0)
  end
  local gap = request.params.gap or 5
  return { vectors = { rectangle({ lo[1] - gap, lo[2] - gap }, { hi[1] + gap, hi[2] + gap }) } }
end
