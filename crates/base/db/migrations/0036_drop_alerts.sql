-- The alerts and the maintenance flag that showed them are gone.
DROP TABLE IF EXISTS alert_sessions;
ALTER TABLE session_state DROP COLUMN maintenance;
