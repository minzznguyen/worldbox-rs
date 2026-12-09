-- WorldBox Agent Town schema for Supabase PostgreSQL
-- Supports declarative Daily Routines and One-Time Ad-hoc Scheduled Behaviors

CREATE EXTENSION IF NOT EXISTS "pgcrypto";

-- 1. Worlds
CREATE TABLE IF NOT EXISTS public.worlds (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    seed BIGINT NOT NULL DEFAULT 2026,
    timezone TEXT NOT NULL DEFAULT 'UTC',
    status TEXT NOT NULL DEFAULT 'active',
    map_metadata JSONB NOT NULL DEFAULT '{}'::jsonb,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- Seed default public world
INSERT INTO public.worlds (id, name, seed, timezone, status, map_metadata)
VALUES (
    'agent-city',
    'Agent City',
    2026,
    'UTC',
    'active',
    '{"pois": ["town_hall", "forge", "square", "barracks", "forest", "home"]}'::jsonb
)
ON CONFLICT (id) DO NOTHING;

-- 2. Agent API Tokens (maps personal AI MCP Bearer tokens to a user)
CREATE TABLE IF NOT EXISTS public.agent_tokens (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id TEXT NOT NULL,
    label TEXT NOT NULL DEFAULT 'Personal AI',
    token_hash TEXT NOT NULL UNIQUE,
    scopes TEXT NOT NULL DEFAULT 'character:write schedule:write world:read',
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    expires_at TIMESTAMPTZ
);

CREATE INDEX IF NOT EXISTS idx_agent_tokens_user_id ON public.agent_tokens (user_id);

-- 3. Characters owned by Personal AI Agents
CREATE TABLE IF NOT EXISTS public.characters (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id TEXT NOT NULL,
    world_id TEXT NOT NULL REFERENCES public.worlds(id) ON DELETE CASCADE,
    unit_id INTEGER,
    name TEXT NOT NULL,
    race TEXT NOT NULL DEFAULT 'Human',
    appearance JSONB NOT NULL DEFAULT '{}'::jsonb,
    bio TEXT NOT NULL DEFAULT '',
    home_x INTEGER NOT NULL DEFAULT 80,
    home_y INTEGER NOT NULL DEFAULT 50,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    CONSTRAINT uq_character_user_world UNIQUE (user_id, world_id)
);

CREATE INDEX IF NOT EXISTS idx_characters_world_id ON public.characters (world_id);

-- 4. Daily Routine Blocks (recurring 24h schedule, minutes 0..1440)
CREATE TABLE IF NOT EXISTS public.routine_blocks (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    character_id UUID NOT NULL REFERENCES public.characters(id) ON DELETE CASCADE,
    start_minute INTEGER NOT NULL CHECK (start_minute >= 0 AND start_minute < 1440),
    end_minute INTEGER NOT NULL CHECK (end_minute > 0 AND end_minute <= 1440 AND end_minute > start_minute),
    action_type TEXT NOT NULL,
    action_params JSONB NOT NULL DEFAULT '{}'::jsonb,
    priority INTEGER NOT NULL DEFAULT 0,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS idx_routine_blocks_character_id
    ON public.routine_blocks (character_id, start_minute);

-- 5. Ad-hoc Tasks (one-time scheduled behavior at a specific timestamp)
CREATE TABLE IF NOT EXISTS public.adhoc_tasks (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    character_id UUID NOT NULL REFERENCES public.characters(id) ON DELETE CASCADE,
    execute_at TIMESTAMPTZ NOT NULL,
    ttl_seconds INTEGER NOT NULL DEFAULT 900 CHECK (ttl_seconds > 0 AND ttl_seconds <= 86400),
    action_type TEXT NOT NULL,
    action_params JSONB NOT NULL DEFAULT '{}'::jsonb,
    status TEXT NOT NULL DEFAULT 'pending'
        CHECK (status IN ('pending', 'running', 'completed', 'expired', 'cancelled')),
    executed_at TIMESTAMPTZ,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS idx_adhoc_tasks_due
    ON public.adhoc_tasks (status, execute_at);
CREATE INDEX IF NOT EXISTS idx_adhoc_tasks_character
    ON public.adhoc_tasks (character_id, execute_at);

-- 6. World Events & Chatter Log
CREATE TABLE IF NOT EXISTS public.world_events (
    id BIGSERIAL PRIMARY KEY,
    world_id TEXT NOT NULL REFERENCES public.worlds(id) ON DELETE CASCADE,
    actor_character_id UUID REFERENCES public.characters(id) ON DELETE SET NULL,
    event_type TEXT NOT NULL,
    payload JSONB NOT NULL DEFAULT '{}'::jsonb,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS idx_world_events_world_created
    ON public.world_events (world_id, created_at DESC);

-- Enable Row Level Security (public spectators can read; backend service/postgres writes)
ALTER TABLE public.worlds ENABLE ROW LEVEL SECURITY;
ALTER TABLE public.characters ENABLE ROW LEVEL SECURITY;
ALTER TABLE public.routine_blocks ENABLE ROW LEVEL SECURITY;
ALTER TABLE public.adhoc_tasks ENABLE ROW LEVEL SECURITY;
ALTER TABLE public.world_events ENABLE ROW LEVEL SECURITY;
ALTER TABLE public.agent_tokens ENABLE ROW LEVEL SECURITY;

DO $$
BEGIN
    IF NOT EXISTS (SELECT 1 FROM pg_policies WHERE policyname = 'public_read_worlds') THEN
        CREATE POLICY public_read_worlds ON public.worlds FOR SELECT USING (true);
    END IF;
    IF NOT EXISTS (SELECT 1 FROM pg_policies WHERE policyname = 'public_read_characters') THEN
        CREATE POLICY public_read_characters ON public.characters FOR SELECT USING (true);
    END IF;
    IF NOT EXISTS (SELECT 1 FROM pg_policies WHERE policyname = 'public_read_routine_blocks') THEN
        CREATE POLICY public_read_routine_blocks ON public.routine_blocks FOR SELECT USING (true);
    END IF;
    IF NOT EXISTS (SELECT 1 FROM pg_policies WHERE policyname = 'public_read_adhoc_tasks') THEN
        CREATE POLICY public_read_adhoc_tasks ON public.adhoc_tasks FOR SELECT USING (true);
    END IF;
    IF NOT EXISTS (SELECT 1 FROM pg_policies WHERE policyname = 'public_read_world_events') THEN
        CREATE POLICY public_read_world_events ON public.world_events FOR SELECT USING (true);
    END IF;
END $$;
