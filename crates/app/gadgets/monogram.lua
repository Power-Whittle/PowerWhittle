-- Monogram: raises the selected letters and the ornaments round them as one 3D piece.
--
-- Write the letters with the Text tool in any font, draw or import the ornaments (scrolls,
-- leaves, a border: any closed vectors), select the lot and run this. The text becomes
-- curves, a gap is cleared round each letter by cutting an offset of it out of the
-- ornaments, then the letters and the ornaments are raised at their own heights and baked
-- into one component. The gap stays a flat floor, so a name can go there afterwards.

gadget = {
  name = "Monogram",
  description = "Raises the selected text and the ornaments round it as one 3D monogram, "
    .. "with a gap cleared between each letter and the ornaments.",
}

local SHAPES = {
  { value = "Angled",
    help = "Rises to a sharp ridge down the middle of each stroke, like a chisel cut" },
  { value = "Round", help = "Rises from the edges and domes over the top" },
  { value = "Flat", help = "One height all over, with straight sides" },
}

settings = {
  { key = "gap", label = "Gap round the letters", type = "length", default = 1.5, min = 0.1,
    help = "How much ornament is cleared away round each letter, so the letters stand apart." },
  { key = "letter_shape", label = "Letter shape", type = "choice",
    choices = SHAPES, default = "Angled",
    help = "How the letters rise from their edges." },
  { key = "letter_height", label = "Letter height", type = "length", default = 4.5, min = 0.1,
    help = "How high the letters stand at their highest point." },
  { key = "ornament_shape", label = "Ornament shape", type = "choice",
    choices = SHAPES, default = "Angled",
    help = "How the ornaments rise from their edges." },
  { key = "ornament_height", label = "Ornament height", type = "length", default = 3, min = 0.1,
    help = "How high the ornaments stand. Keep it below the letter height so the letters "
      .. "stand out." },
  { key = "bake", label = "Bake into one component", type = "boolean", default = true,
    help = "Join the letters and ornaments into one component. Your other components are "
      .. "left as they are." },
}

local PROFILE = { Angled = "angular", Round = "round", Flat = "flat" }

-- Whether boxes a and b come within `grow` of each other.
local function near(a, b, grow)
  return a.min.x - grow < b.max.x and b.min.x - grow < a.max.x
    and a.min.y - grow < b.max.y and b.min.y - grow < a.max.y
end

local function joined(a, b)
  if a == nil then return b end
  return {
    min = { x = math.min(a.min.x, b.min.x), y = math.min(a.min.y, b.min.y) },
    max = { x = math.max(a.max.x, b.max.x), y = math.max(a.max.y, b.max.y) },
  }
end

-- Raises the vectors `ids` as one component and gives back its id.
local function raise(ids, name, look, height)
  cutcraft.select(ids)
  local p = {
    name = name, profile = PROFILE[look] or "angular", angle = 45,
    height = 0, base = 0, combine = "add",
  }
  if p.profile == "flat" then p.height = height else p.total_height = height end
  return cutcraft.run("create_shape", p)[1]
end

function run(s)
  local letters, ornaments, open = {}, {}, 0
  local around
  for _, id in ipairs(cutcraft.selection()) do
    local item = cutcraft.item(id)
    if item.kind == "text" then
      table.insert(letters, id)
      around = joined(around, item.bounds)
    elseif item.closed then
      table.insert(ornaments, id)
    else
      open = open + 1
    end
  end
  if #letters == 0 then
    error("Select some text to monogram: write the letters with the Text tool, then select "
      .. "them with any ornaments round them and run Monogram again", 0)
  end

  cutcraft.select(letters)
  cutcraft.run("convert_text_to_curves")

  -- each ornament near the letters loses what lies within the gap of them
  local pieces = {}
  for _, ornament in ipairs(ornaments) do
    if near(cutcraft.item(ornament).bounds, around, s.gap) then
      cutcraft.select(letters)
      local cutter = cutcraft.run("offset_vectors",
        { distance = s.gap, corners = "round", keep_original = true })
      local pick = { ornament }
      for _, id in ipairs(cutter) do table.insert(pick, id) end
      cutcraft.select(pick)
      cutcraft.run("subtract_vectors", { cut_from = "first_picked" })
      -- what is left of it, which may be several pieces or none
      for _, id in ipairs(cutcraft.selection()) do table.insert(pieces, id) end
    else
      table.insert(pieces, ornament)
    end
  end

  local made = { raise(letters, "Monogram letters", s.letter_shape, s.letter_height) }
  if #pieces > 0 then
    table.insert(made, raise(pieces, "Monogram ornaments", s.ornament_shape, s.ornament_height))
  end
  if s.bake and #made > 1 then
    cutcraft.select(made)
    cutcraft.run("bake_components", { only_selected = true })
  end

  if #ornaments == 0 then
    print("No ornaments were selected, so only the letters were raised. Select closed "
      .. "vectors round the text with it to raise them too.")
  elseif #pieces == 0 then
    print("The gap covered the whole of every ornament, so only the letters were raised. "
      .. "Make the gap smaller to keep some of them.")
  end
  if open > 0 then
    print("Open vectors were left out: an ornament needs to be a closed shape.")
  end
end
