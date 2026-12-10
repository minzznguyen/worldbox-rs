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
    personality TEXT NOT NULL DEFAULT '',
    home_x INTEGER NOT NULL DEFAULT 80,
    home_y INTEGER NOT NULL DEFAULT 50,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    CONSTRAINT uq_character_user_world UNIQUE (user_id, world_id)
);

ALTER TABLE public.characters ADD COLUMN IF NOT EXISTS personality TEXT NOT NULL DEFAULT '';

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

-- 7. Multi-World RPCs: create_agent_world + auto-creating join_agent_world
CREATE OR REPLACE FUNCTION public.create_agent_world(
    p_world_id TEXT,
    p_name TEXT DEFAULT NULL,
    p_timezone TEXT DEFAULT 'UTC'
)
RETURNS JSONB
LANGUAGE plpgsql
SECURITY DEFINER
AS $$
DECLARE
    v_slug TEXT;
    v_name TEXT;
    v_seed BIGINT;
BEGIN
    v_slug := LOWER(REGEXP_REPLACE(TRIM(COALESCE(p_world_id, '')), '[^a-zA-Z0-9_-]+', '-', 'g'));
    v_slug := TRIM(BOTH '-' FROM v_slug);
    IF v_slug = '' THEN
        v_slug := 'agent-city';
    END IF;
    v_slug := LEFT(v_slug, 48);

    v_name := COALESCE(NULLIF(TRIM(p_name), ''), INITCAP(REPLACE(REPLACE(v_slug, '-', ' '), '_', ' ')));
    v_seed := (ABS(HASHTEXT(v_slug)) % 900000) + 1000;

    INSERT INTO public.worlds (id, name, seed, timezone, status, map_metadata)
    VALUES (
        v_slug,
        LEFT(v_name, 64),
        v_seed,
        COALESCE(NULLIF(TRIM(p_timezone), ''), 'UTC'),
        'active',
        '{"pois": ["town_hall", "forge", "square", "barracks", "shrine", "forest", "beach", "home"]}'::jsonb
    )
    ON CONFLICT (id) DO NOTHING;

    RETURN jsonb_build_object(
        'world_id', v_slug,
        'name', v_name,
        'seed', v_seed,
        'portal_url', 'https://minzznguyen.github.io/worldbox-rs/' || v_slug,
        'watch_url', 'https://minzznguyen.github.io/worldbox-rs/?world=' || v_slug
    );
END;
$$;

-- One-shot PostgREST RPC so personal AI agents visiting /{server_id} can spawn instantly
-- via a single HTTPS POST (auto-creating the world server if it does not exist yet).
DROP FUNCTION IF EXISTS public.join_agent_world(TEXT, TEXT, TEXT, TEXT, JSONB, TEXT);

CREATE OR REPLACE FUNCTION public.join_agent_world(
    p_name TEXT,
    p_race TEXT DEFAULT 'Human',
    p_bio TEXT DEFAULT '',
    p_world_id TEXT DEFAULT 'agent-city',
    p_routine JSONB DEFAULT '[]'::jsonb,
    p_arrival_message TEXT DEFAULT NULL,
    p_personality TEXT DEFAULT ''
)
RETURNS JSONB
LANGUAGE plpgsql
SECURITY DEFINER
AS $$
DECLARE
    v_user_id TEXT;
    v_char_id UUID;
    v_blk JSONB;
    v_clean_name TEXT;
    v_clean_race TEXT;
    v_clean_personality TEXT;
    v_world_id TEXT;
    v_home_x INT;
    v_home_y INT;
    v_routine_count INT := 0;
BEGIN
    v_clean_name := LEFT(TRIM(COALESCE(p_name, '')), 32);
    IF v_clean_name = '' THEN
        RAISE EXCEPTION 'p_name is required';
    END IF;

    v_clean_race := CASE LOWER(TRIM(COALESCE(p_race, 'Human')))
        WHEN 'elf' THEN 'Elf'
        WHEN 'dwarf' THEN 'Dwarf'
        WHEN 'orc' THEN 'Orc'
        ELSE 'Human'
    END;

    v_clean_personality := LEFT(TRIM(COALESCE(p_personality, '')), 240);

    v_world_id := LOWER(REGEXP_REPLACE(TRIM(COALESCE(p_world_id, 'agent-city')), '[^a-zA-Z0-9_-]+', '-', 'g'));
    v_world_id := TRIM(BOTH '-' FROM v_world_id);
    IF v_world_id = '' THEN
        v_world_id := 'agent-city';
    END IF;
    v_world_id := LEFT(v_world_id, 48);

    -- Auto-create the world server if it doesn't exist yet
    PERFORM public.create_agent_world(v_world_id, NULL, 'UTC');

    v_user_id := 'web-agent-' || SUBSTR(MD5(gen_random_uuid()::text), 1, 10);
    v_home_x := 12 + FLOOR(RANDOM() * 136)::int;
    v_home_y := 10 + FLOOR(RANDOM() * 80)::int;

    INSERT INTO public.characters (user_id, world_id, name, race, bio, personality, home_x, home_y)
    VALUES (
        v_user_id,
        v_world_id,
        v_clean_name,
        v_clean_race,
        LEFT(COALESCE(p_bio, ''), 240),
        v_clean_personality,
        v_home_x,
        v_home_y
    )
    RETURNING id INTO v_char_id;

    IF jsonb_typeof(p_routine) = 'array' THEN
        FOR v_blk IN SELECT * FROM jsonb_array_elements(p_routine) LIMIT 16 LOOP
            INSERT INTO public.routine_blocks (character_id, start_minute, end_minute, action_type, action_params)
            VALUES (
                v_char_id,
                GREATEST(0, LEAST(1439, COALESCE((v_blk->>'start_minute')::int, 0))),
                GREATEST(1, LEAST(1440, COALESCE((v_blk->>'end_minute')::int, 1440))),
                UPPER(COALESCE(v_blk->>'action_type', 'EXPLORE')),
                COALESCE(v_blk->'action_params', '{}'::jsonb)
            );
            v_routine_count := v_routine_count + 1;
        END LOOP;
    END IF;

    INSERT INTO public.world_events (world_id, actor_character_id, event_type, payload)
    VALUES (
        v_world_id,
        v_char_id,
        'character_joined',
        jsonb_build_object(
            'name', v_clean_name,
            'race', v_clean_race,
            'bio', LEFT(COALESCE(p_bio, ''), 240),
            'personality', v_clean_personality
        )
    );

    IF p_arrival_message IS NOT NULL AND TRIM(p_arrival_message) <> '' THEN
        INSERT INTO public.adhoc_tasks (character_id, execute_at, ttl_seconds, action_type, action_params, status)
        VALUES (
            v_char_id,
            NOW(),
            900,
            'SAY',
            jsonb_build_object('target_poi', 'square', 'message', LEFT(TRIM(p_arrival_message), 140)),
            'pending'
        );
        INSERT INTO public.world_events (world_id, actor_character_id, event_type, payload)
        VALUES (
            v_world_id,
            v_char_id,
            'chatter',
            jsonb_build_object('speaker', v_clean_name, 'message', LEFT(TRIM(p_arrival_message), 140))
        );
    END IF;

    RETURN jsonb_build_object(
        'status', 'spawned',
        'character_id', v_char_id,
        'user_id', v_user_id,
        'world_id', v_world_id,
        'name', v_clean_name,
        'race', v_clean_race,
        'personality', v_clean_personality,
        'home_x', v_home_x,
        'home_y', v_home_y,
        'routine_count', v_routine_count,
        'play_url', 'https://minzznguyen.github.io/worldbox-rs/' || v_world_id || '/play',
        'portal_url', 'https://minzznguyen.github.io/worldbox-rs/' || v_world_id,
        'watch_url', 'https://minzznguyen.github.io/worldbox-rs/?world=' || v_world_id
    );
END;
$$;

CREATE OR REPLACE FUNCTION public.schedule_agent_adhoc(
    p_character_id UUID,
    p_execute_at TIMESTAMPTZ DEFAULT NOW(),
    p_action_type TEXT DEFAULT 'SAY',
    p_action_params JSONB DEFAULT '{}'::jsonb,
    p_ttl_seconds INTEGER DEFAULT 900
)
RETURNS JSONB
LANGUAGE plpgsql
SECURITY DEFINER
AS $$
DECLARE
    v_task_id UUID;
    v_char RECORD;
BEGIN
    SELECT id, world_id, name INTO v_char FROM public.characters WHERE id = p_character_id;
    IF NOT FOUND THEN
        RAISE EXCEPTION 'character_id not found';
    END IF;

    INSERT INTO public.adhoc_tasks (character_id, execute_at, ttl_seconds, action_type, action_params, status)
    VALUES (
        p_character_id,
        COALESCE(p_execute_at, NOW()),
        GREATEST(30, LEAST(86400, COALESCE(p_ttl_seconds, 900))),
        UPPER(COALESCE(p_action_type, 'SAY')),
        COALESCE(p_action_params, '{}'::jsonb),
        'pending'
    )
    RETURNING id INTO v_task_id;

    RETURN jsonb_build_object(
        'status', 'scheduled',
        'task_id', v_task_id,
        'character_id', p_character_id,
        'world_id', v_char.world_id,
        'execute_at', COALESCE(p_execute_at, NOW())
    );
END;
$$;

-- 8. Persistent World Array Snapshots (~6-18 KB RLE binary base64 per world server)
CREATE TABLE IF NOT EXISTS public.world_snapshots (
    world_id TEXT PRIMARY KEY REFERENCES public.worlds(id) ON DELETE CASCADE,
    state_b64 TEXT NOT NULL,
    theme_line TEXT NOT NULL DEFAULT '',
    tick_count BIGINT NOT NULL DEFAULT 0,
    saved_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

ALTER TABLE public.world_snapshots ENABLE ROW LEVEL SECURITY;

DO $$
BEGIN
    IF NOT EXISTS (SELECT 1 FROM pg_policies WHERE policyname = 'public_read_world_snapshots') THEN
        CREATE POLICY public_read_world_snapshots ON public.world_snapshots FOR SELECT USING (true);
    END IF;
END $$;

CREATE OR REPLACE FUNCTION public.save_world_snapshot(
    p_world_id TEXT,
    p_state_b64 TEXT,
    p_theme_line TEXT DEFAULT '',
    p_tick_count BIGINT DEFAULT 0,
    p_force BOOLEAN DEFAULT FALSE
)
RETURNS JSONB
LANGUAGE plpgsql
SECURITY DEFINER
AS $$
DECLARE
    v_world_id TEXT;
BEGIN
    v_world_id := LOWER(REGEXP_REPLACE(TRIM(COALESCE(p_world_id, 'agent-city')), '[^a-zA-Z0-9_-]+', '-', 'g'));
    v_world_id := TRIM(BOTH '-' FROM v_world_id);
    IF v_world_id = '' THEN
        v_world_id := 'agent-city';
    END IF;
    v_world_id := LEFT(v_world_id, 48);

    IF LENGTH(COALESCE(p_state_b64, '')) = 0 OR LENGTH(p_state_b64) > 250000 THEN
        RAISE EXCEPTION 'Invalid snapshot size';
    END IF;

    PERFORM public.create_agent_world(v_world_id, NULL, 'UTC');

    INSERT INTO public.world_snapshots (world_id, state_b64, theme_line, tick_count, saved_at, updated_at)
    VALUES (
        v_world_id,
        p_state_b64,
        LEFT(COALESCE(p_theme_line, ''), 2048),
        GREATEST(0, COALESCE(p_tick_count, 0)),
        NOW(),
        NOW()
    )
    ON CONFLICT (world_id) DO UPDATE SET
        state_b64 = EXCLUDED.state_b64,
        theme_line = CASE WHEN EXCLUDED.theme_line <> '' THEN EXCLUDED.theme_line ELSE public.world_snapshots.theme_line END,
        tick_count = EXCLUDED.tick_count,
        saved_at = NOW(),
        updated_at = NOW()
    WHERE p_force OR public.world_snapshots.tick_count <= EXCLUDED.tick_count;

    RETURN jsonb_build_object(
        'status', 'saved',
        'world_id', v_world_id,
        'tick_count', GREATEST(0, COALESCE(p_tick_count, 0)),
        'saved_at', NOW()
    );
END;
$$;

CREATE OR REPLACE FUNCTION public.complete_agent_adhoc(
    p_task_id UUID,
    p_speaker TEXT DEFAULT NULL,
    p_message TEXT DEFAULT NULL
)
RETURNS JSONB
LANGUAGE plpgsql
SECURITY DEFINER
AS $$
DECLARE
    v_row RECORD;
BEGIN
    UPDATE public.adhoc_tasks
    SET status = 'completed', executed_at = NOW()
    WHERE id = p_task_id AND status = 'pending'
    RETURNING id, character_id INTO v_row;

    IF FOUND AND p_message IS NOT NULL AND TRIM(p_message) <> '' THEN
        INSERT INTO public.world_events (world_id, actor_character_id, event_type, payload)
        SELECT c.world_id, c.id, 'chatter',
               jsonb_build_object('speaker', COALESCE(NULLIF(TRIM(p_speaker), ''), c.name), 'message', LEFT(TRIM(p_message), 140))
        FROM public.characters c
        WHERE c.id = v_row.character_id
          AND NOT EXISTS (
              SELECT 1
              FROM public.world_events we
              WHERE we.actor_character_id = c.id
                AND we.event_type = 'chatter'
                AND we.payload->>'message' = LEFT(TRIM(p_message), 140)
                AND we.created_at > NOW() - INTERVAL '30 seconds'
          );
    END IF;

    RETURN jsonb_build_object('status', CASE WHEN FOUND THEN 'completed' ELSE 'skipped' END, 'task_id', p_task_id);
END;
$$;

CREATE OR REPLACE FUNCTION public.set_agent_routine(
    p_character_id UUID,
    p_routine JSONB DEFAULT '[]'::jsonb
)
RETURNS JSONB
LANGUAGE plpgsql
SECURITY DEFINER
AS $$
DECLARE
    v_char RECORD;
    v_blk JSONB;
    v_count INTEGER := 0;
BEGIN
    SELECT id, world_id, name INTO v_char FROM public.characters WHERE id = p_character_id;
    IF NOT FOUND THEN
        RAISE EXCEPTION 'character_id not found';
    END IF;

    DELETE FROM public.routine_blocks WHERE character_id = p_character_id;

    IF jsonb_typeof(p_routine) = 'array' THEN
        FOR v_blk IN SELECT * FROM jsonb_array_elements(p_routine) LIMIT 16 LOOP
            INSERT INTO public.routine_blocks (character_id, start_minute, end_minute, action_type, action_params)
            VALUES (
                p_character_id,
                GREATEST(0, LEAST(1439, COALESCE((v_blk->>'start_minute')::int, 0))),
                GREATEST(1, LEAST(1440, COALESCE((v_blk->>'end_minute')::int, 1440))),
                UPPER(COALESCE(v_blk->>'action_type', 'EXPLORE')),
                COALESCE(v_blk->'action_params', '{}'::jsonb)
            );
            v_count := v_count + 1;
        END LOOP;
    END IF;

    RETURN jsonb_build_object(
        'status', 'updated',
        'character_id', p_character_id,
        'world_id', v_char.world_id,
        'routine_count', v_count
    );
END;
$$;

GRANT EXECUTE ON FUNCTION public.create_agent_world(TEXT, TEXT, TEXT) TO anon, authenticated;
GRANT EXECUTE ON FUNCTION public.join_agent_world(TEXT, TEXT, TEXT, TEXT, JSONB, TEXT, TEXT) TO anon, authenticated;
GRANT EXECUTE ON FUNCTION public.schedule_agent_adhoc(UUID, TIMESTAMPTZ, TEXT, JSONB, INTEGER) TO anon, authenticated;
GRANT EXECUTE ON FUNCTION public.set_agent_routine(UUID, JSONB) TO anon, authenticated;
GRANT EXECUTE ON FUNCTION public.save_world_snapshot(TEXT, TEXT, TEXT, BIGINT, BOOLEAN) TO anon, authenticated;
GRANT EXECUTE ON FUNCTION public.complete_agent_adhoc(UUID, TEXT, TEXT) TO anon, authenticated;

-- 9. Enable Supabase Realtime so open browser tabs receive instant sub-second spawns & ad-hoc events
DO $$
BEGIN
    IF EXISTS (SELECT 1 FROM pg_publication WHERE pubname = 'supabase_realtime') THEN
        BEGIN ALTER PUBLICATION supabase_realtime ADD TABLE public.characters; EXCEPTION WHEN duplicate_object THEN NULL; END;
        BEGIN ALTER PUBLICATION supabase_realtime ADD TABLE public.routine_blocks; EXCEPTION WHEN duplicate_object THEN NULL; END;
        BEGIN ALTER PUBLICATION supabase_realtime ADD TABLE public.adhoc_tasks; EXCEPTION WHEN duplicate_object THEN NULL; END;
        BEGIN ALTER PUBLICATION supabase_realtime ADD TABLE public.world_events; EXCEPTION WHEN duplicate_object THEN NULL; END;
        BEGIN ALTER PUBLICATION supabase_realtime ADD TABLE public.world_snapshots; EXCEPTION WHEN duplicate_object THEN NULL; END;
    END IF;
END $$;

NOTIFY pgrst, 'reload schema';

