-- Trusted bridge. Scripts receive only the public proxies and game functions.
local names, objects, values, dirty, created, sounds = {}, {}, {}, {}, {}, {}
local kinds, clips, player, xmax, zmax = ...
local game
local round = math.floor
local function number(v, lo, hi, field)
    if type(v) ~= "number" or not (lo <= v and v <= hi) then
        error(field .. " must be between " .. round(lo*100+0.5)/100 .. " and " .. round(hi*100+0.5)/100, 3)
    end
    return v
end

local function register(data)
    local id = #objects + 1
    data.id = id
    local proxy = setmetatable({}, {
        __index = function(_, k)
            if id == player and game then
                if k == "x" or k == "z" then return game[k] end
                if k == "y" then return game.lift end
            end
            if k == "tint" then return {data.r, data.g, data.b} end
            return data[k]
        end,
        __newindex = function(_, k, v)
            if k == "hidden" then
                if type(v) ~= "boolean" then error("hidden requires a boolean", 2) end
                game.hidden[id] = v
                return
            elseif k == "tint" then
                if type(v) ~= "table" then error("Assign tint = {red, green, blue}", 2) end
                data.r = number(v[1], 0, 255, "red")
                data.g = number(v[2], 0, 255, "green")
                data.b = number(v[3], 0, 255, "blue")
            elseif k == "x" or k == "y" or k == "z" then
                local bound = k == "x" and xmax or k == "z" and zmax or 1000
                number(v, -bound, bound, k)
                if id == player then
                    game[k == "y" and "lift" or k] = v
                    return
                end
                data[k] = v
            else
                error("Unknown or read-only object field " .. tostring(k), 2)
            end
            dirty[id] = data
        end
    })
    objects[id], values[id] = proxy, data
    if not names[data.name] then names[data.name] = proxy end
    return proxy
end

local function target(ref)
    if type(ref) == "table" then ref = ref.id end
    return objects[ref] or names[ref] or error("Unknown object " .. tostring(ref), 3)
end

local function create(kind, name, x, y, z)
    if not kinds[kind] then error("Unknown object kind " .. tostring(kind), 2) end
    if type(name) ~= "string" or #name == 0 or #name > 128 or names[name] then
        error("Use a unique object name (1–128 bytes)", 2)
    end
    if #objects >= 10000 or #created >= 64 then error("Object creation limit reached", 2) end
    local data = {name=name, kind=kind, r=255, g=255, b=255, taken=false, hidden=false, extensions=0}
    local obj = register(data)
    obj.x, obj.y, obj.z = x, y, z
    created[#created+1] = data
    return obj
end

local function sound(name, mode)
    if not clips[name] then error("Unknown sound " .. tostring(name), 3) end
    if #sounds >= 16 then error("Too many sounds in one frame", 3) end
    sounds[#sounds+1] = {name, mode}
end

local function begin(frame)
    game = frame
    dirty, created, sounds = {}, {}, {}
    local hidden = frame.hidden
    frame.hidden = setmetatable({}, {
        __index = hidden,
        __newindex = function(_, id, value)
            if not objects[id] then error("Unknown object id in game.hidden", 2) end
            if type(value) ~= "boolean" then error("game.hidden requires a boolean", 2) end
            hidden[id] = value
        end,
        __pairs = function() return next, hidden, nil end
    })
    game.objects = names
    game.create = create
    game.move = function(ref,x,y,z)
        local o = target(ref)
        o.x, o.y, o.z = x, y, z
    end
    game.tint = function(ref,r,g,b) target(ref).tint = {r,g,b} end
    game.play = function(name, loop) sound(name, loop and "loop" or "once") end
    game.stop = function(name) sound(name, "stop") end
    local travel = {}
    game.checkpoint = function() travel.action = "checkpoint" end
    game.respawn = function() travel.action = "respawn" end
    game.transition = function(file)
        if type(file) ~= "string" or #file == 0 or #file > 255 then
            error("game.transition requires a level filename", 2)
        end
        travel.action, travel.destination = "go", file
    end
    local public = setmetatable({}, {
        __index = frame,
        __newindex = function(_, k, v)
            if k == "speed" or k == "x" or k == "z" or k == "lift" then
                if type(v) ~= "number" or v ~= v or v < -3.4e38 or v > 3.4e38 then
                    error("game." .. k .. " requires a finite number", 2)
                end
            elseif k == "finish" and type(v) ~= "boolean" then
                error("game.finish requires a boolean", 2)
            elseif k == "message" and v ~= nil and type(v) ~= "number" and type(v) ~= "string" then
                error("game.message requires text", 2)
            end
            frame[k] = v
        end,
        __pairs = function() return next, frame, nil end
    })
    return dirty, created, sounds, public, travel
end

return register, begin, objects, values
