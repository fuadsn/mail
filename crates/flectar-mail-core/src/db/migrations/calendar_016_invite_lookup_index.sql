-- Invitation lookup matches both the owning account and the iCalendar UID.
-- Keep the account prefix for startup's owner scan instead of adding another
-- index alongside the one that already holds every event's account.
DROP INDEX idx_events_account;
CREATE INDEX idx_events_account ON calendar_events(account_id, ical_uid);
