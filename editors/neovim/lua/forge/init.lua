local M = {}

local valid_modes = {
  tutor = true,
  reviewer = true,
  debugger = true,
  architect = true,
}

local defaults = {
  -- A string executable or an argv prefix. Use { "cargo", "run", "-p", "forge-cli", "--bin", "forge", "--" }
  -- when developing Forge without installing the binary.
  command = "forge",
  default_mode = "reviewer",
  insert_on_watch = true,
  review_git_diff = true,
  provider = "mock",
  -- Set both name and base_url to select a local provider connection. `model` is optional.
  connection = nil,
  env = nil,
}

local config = vim.deepcopy(defaults)
local state = {
  watching = false,
  mode = defaults.default_mode,
  worker = nil,
  reactions = {},
  reaction_buffer = nil,
}

local function command_argv()
  if type(config.command) == "string" then
    return { config.command }
  end
  return vim.deepcopy(config.command)
end

local function workspace_for(path)
  return vim.fs.root(path, { ".git", "Cargo.toml", "package.json", "Makefile" }) or vim.fn.getcwd()
end

local function mode_or_error(mode)
  mode = mode == "" and state.mode or mode
  if not valid_modes[mode] then
    error("Forge reaction type must be tutor, reviewer, debugger, or architect")
  end
  return mode
end

local function render_reactions()
  if not (state.reaction_buffer and vim.api.nvim_buf_is_valid(state.reaction_buffer)) then
    return
  end

  local lines = { "Forge reactions", "" }
  for _, reaction in ipairs(state.reactions) do
    table.insert(lines, string.format("[%s] %s — %s", reaction.mode, reaction.path, reaction.summary))
    for _, guidance in ipairs(reaction.guidance) do
      table.insert(lines, "  • " .. guidance)
    end
    table.insert(lines, "")
  end
  vim.bo[state.reaction_buffer].modifiable = true
  vim.api.nvim_buf_set_lines(state.reaction_buffer, 0, -1, false, lines)
  vim.bo[state.reaction_buffer].modifiable = false
end

local function show_reactions()
  if state.reaction_buffer and vim.api.nvim_buf_is_valid(state.reaction_buffer) then
    vim.cmd("botright split")
    vim.api.nvim_win_set_buf(0, state.reaction_buffer)
  else
    vim.cmd("botright new")
    state.reaction_buffer = vim.api.nvim_get_current_buf()
    vim.bo[state.reaction_buffer].buftype = "nofile"
    vim.bo[state.reaction_buffer].bufhidden = "hide"
    vim.bo[state.reaction_buffer].swapfile = false
    vim.bo[state.reaction_buffer].modifiable = false
    vim.api.nvim_buf_set_name(state.reaction_buffer, "Forge Reactions")
  end
  render_reactions()
end

local function comment_prefix(buffer)
  local filetype = vim.bo[buffer].filetype
  if filetype == "sh" or filetype == "bash" or filetype == "zsh" or filetype == "python" then
    return "#"
  end
  if filetype == "lua" then
    return "--"
  end
  return "//"
end

local function inline_guidance(reaction)
  for _, item in ipairs(reaction.guidance) do
    local line, comment = item:match("^INLINE:%s*L(%d+)%s*|%s*(.+)")
    if line and comment then
      return tonumber(line), comment
    end
  end
  for _, item in ipairs(reaction.guidance) do
    local comment = item:match("^INLINE:%s*(.+)")
    if comment then
      return nil, comment
    end
  end
  return nil, reaction.guidance[1] or reaction.summary
end

local function insert_reaction(buffer, fallback_row, reaction)
  if not vim.api.nvim_buf_is_valid(buffer) or not vim.bo[buffer].modifiable then
    return
  end
  local prefix = comment_prefix(buffer)
  local line, guidance = inline_guidance(reaction)
  local insertion_row = fallback_row
  if line then
    insertion_row = math.min(math.max(line - 1, 0), vim.api.nvim_buf_line_count(buffer))
  end
  local comment = string.format("%s Forge %s: %s", prefix, reaction.mode, guidance)
  vim.api.nvim_buf_set_lines(buffer, insertion_row, insertion_row, false, { "", comment })
end

local function record_reaction(mode, relative_path, response, insertion)
  local reaction = {
    mode = mode,
    path = relative_path,
    summary = response.summary or "Forge returned no summary.",
    guidance = response.guidance or {},
  }
  table.insert(state.reactions, 1, reaction)
  render_reactions()
  if insertion then
    insert_reaction(insertion.buffer, insertion.row, reaction)
  end
  vim.notify(string.format("Forge %s: %s", mode, reaction.summary), vim.log.levels.INFO)
end

local function react(buffer, mode, insert)
  if not vim.api.nvim_buf_is_valid(buffer) or vim.bo[buffer].buftype ~= "" then
    return
  end
  local path = vim.api.nvim_buf_get_name(buffer)
  if path == "" then
    vim.notify("Forge needs a saved file to build workspace context.", vim.log.levels.WARN)
    return
  end

  mode = mode_or_error(mode)
  local workspace = workspace_for(path)
  local relative_path = vim.fs.relpath(workspace, path) or path
  local insertion = nil
  if insert then
    local window = vim.fn.bufwinid(buffer)
    if window ~= -1 then
      insertion = {
        buffer = buffer,
        row = vim.api.nvim_win_get_cursor(window)[1] - 1,
      }
    end
  end
  local argv = command_argv()
  vim.list_extend(argv, {
    "--format", "json", "ai", "mentor", mode,
    "--workspace", workspace,
    "--focused", relative_path,
  })
  if config.provider then
    vim.list_extend(argv, { "--provider", config.provider })
  end
  if config.connection then
    vim.list_extend(argv, {
      "--connection-name", config.connection.name,
      "--base-url", config.connection.base_url,
    })
    if config.connection.model then
      vim.list_extend(argv, { "--model", config.connection.model })
    end
  end
  if mode == "reviewer" and config.review_git_diff then
    table.insert(argv, "--git-diff")
  end

  local activity = mode == "reviewer" and "reviewing Git diff" or "generating reaction"
  vim.notify(string.format("Forge %s: %s…", mode, activity), vim.log.levels.INFO)

  local stderr = {}
  vim.fn.jobstart(argv, {
    stdout_buffered = true,
    stderr_buffered = true,
    env = config.env,
    on_exit = function(_, code, _)
      vim.schedule(function()
        if code ~= 0 then
          local detail = table.concat(stderr, "\n"):gsub("%s+$", "")
          vim.notify(
            "Forge reaction failed" .. (detail ~= "" and (": " .. detail) or "."),
            vim.log.levels.ERROR
          )
        end
      end)
    end,
    on_stderr = function(_, data, _)
      vim.list_extend(stderr, data)
    end,
    on_stdout = function(_, data, _)
      local output = table.concat(data, "\n")
      if output == "" then
        return
      end
      vim.schedule(function()
        local ok, response = pcall(vim.json.decode, output)
        if not ok then
          vim.notify("Forge returned invalid reaction JSON; run :messages for details.", vim.log.levels.ERROR)
          return
        end
        record_reaction(mode, relative_path, response, insertion)
      end)
    end,
  })
end

function M.react(mode)
  react(vim.api.nvim_get_current_buf(), mode or state.mode, false)
end

local function watch_argv(workspace, mode)
  local argv = command_argv()
  vim.list_extend(argv, {
    "--format", "json", "ai", "mentor", mode,
    "--workspace", workspace,
    "--watch",
  })
  if config.provider then
    vim.list_extend(argv, { "--provider", config.provider })
  end
  if config.connection then
    vim.list_extend(argv, {
      "--connection-name", config.connection.name,
      "--base-url", config.connection.base_url,
    })
    if config.connection.model then
      vim.list_extend(argv, { "--model", config.connection.model })
    end
  end
  if mode == "reviewer" and config.review_git_diff then
    table.insert(argv, "--git-diff")
  end
  return argv
end

local function first_changed_row(workspace, relative_path)
  local diff = vim.fn.systemlist({
    "git", "-C", workspace, "diff", "--unified=0", "--", relative_path,
  })
  if #diff == 0 then
    local full_path = vim.fs.joinpath(workspace, relative_path)
    diff = vim.fn.systemlist({ "git", "diff", "--no-index", "--unified=0", "/dev/null", full_path })
  end

  local new_line = nil
  for _, line in ipairs(diff) do
    local start = line:match("^@@ %-%d+,?%d* %+(%d+),?%d* @@")
    if start then
      new_line = tonumber(start)
    elseif new_line and line:sub(1, 1) == "+" and line:sub(1, 3) ~= "+++" then
      return new_line - 1
    elseif new_line and line:sub(1, 1) == " " then
      new_line = new_line + 1
    end
  end
  return nil
end

local function process_watch_response(workspace, mode, line)
  if line == "" then
    return
  end
  local ok, event = pcall(vim.json.decode, line)
  if not ok or not event.response or not event.path then
    return
  end
  local buffer = vim.fn.bufnr(vim.fs.joinpath(workspace, event.path), false)
  local insertion = nil
  if config.insert_on_watch and buffer ~= -1 and vim.api.nvim_buf_is_valid(buffer) then
    insertion = { buffer = buffer, row = first_changed_row(workspace, event.path) or 0 }
  end
  record_reaction(mode, event.path, event.response, insertion)
end

local function start_watch_worker(workspace, mode)
  local worker = { workspace = workspace, partial = "", stderr = {} }
  local job_id
  job_id = vim.fn.jobstart(watch_argv(workspace, mode), {
    env = config.env,
    on_stdout = function(_, data, _)
      data[1] = worker.partial .. data[1]
      for index = 1, #data - 1 do
        local message = data[index]
        vim.schedule(function()
          process_watch_response(workspace, mode, message)
        end)
      end
      worker.partial = data[#data]
    end,
    on_stderr = function(_, data, _)
      vim.list_extend(worker.stderr, data)
    end,
    on_exit = function(_, code, _)
      vim.schedule(function()
        if state.worker and state.worker.id == job_id then
          state.worker = nil
          state.watching = false
          if code ~= 0 then
            local detail = table.concat(worker.stderr, "\n"):gsub("%s+$", "")
            vim.notify(
              "Forge watch stopped unexpectedly (exit " .. code .. ")"
                .. (detail ~= "" and (": " .. detail) or "."),
              vim.log.levels.ERROR
            )
          end
        end
      end)
    end,
  })
  if job_id <= 0 then
    error("Failed to start Forge watch worker")
  end
  worker.id = job_id
  state.worker = worker
end

function M.watch(mode)
  if mode == "off" then
    state.watching = false
    if state.worker then
      vim.fn.jobstop(state.worker.id)
      state.worker = nil
    end
    vim.notify("Forge save reactions disabled.")
    return
  end
  state.mode = mode_or_error(mode or state.mode)
  local buffer = vim.api.nvim_get_current_buf()
  local path = vim.api.nvim_buf_get_name(buffer)
  if path == "" then
    error("Forge watch needs a saved file to determine the workspace")
  end
  local workspace = workspace_for(path)
  if state.worker then
    vim.fn.jobstop(state.worker.id)
    state.worker = nil
  end
  start_watch_worker(workspace, state.mode)
  state.watching = true
  vim.notify("Forge watch worker started for " .. workspace .. " as " .. state.mode .. ".")
end

function M.setup(options)
  config = vim.tbl_deep_extend("force", vim.deepcopy(defaults), options or {})
  state.mode = config.default_mode
  mode_or_error(state.mode)
  if config.connection and (not config.connection.name or not config.connection.base_url) then
    error("Forge connection requires both name and base_url")
  end

  vim.api.nvim_create_user_command("ForgeReact", function(args)
    M.react(args.args)
  end, { nargs = "?", complete = function() return vim.tbl_keys(valid_modes) end })
  vim.api.nvim_create_user_command("ForgeWatch", function(args)
    M.watch(args.args)
  end, { nargs = "?", complete = function() return { "tutor", "reviewer", "debugger", "architect", "off" } end })
  vim.api.nvim_create_user_command("ForgeReactions", show_reactions, {})

end

return M
