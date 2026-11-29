-- The last error Caddy logged while it tried to get a certificate for a domain
-- (docs/contracts/storage.md, decision 0009). Adds nullable columns only, so it runs on a
-- database with live data.

ALTER TABLE domain_checks ADD COLUMN issuance_reason TEXT
    CHECK (issuance_reason IN ('caa', 'rate_limited', 'challenge_failed', 'unauthorized', 'other'));
ALTER TABLE domain_checks ADD COLUMN issuance_message TEXT;
ALTER TABLE domain_checks ADD COLUMN issuance_failed_at INTEGER;

-- A domain that turns active has its certificate, so the last error is history.
CREATE TRIGGER domains_active_clears_issuance_error
AFTER UPDATE OF state ON domains
WHEN NEW.state = 'active' AND OLD.state <> 'active'
BEGIN
    UPDATE domain_checks
    SET issuance_reason = NULL, issuance_message = NULL, issuance_failed_at = NULL
    WHERE domain_id = NEW.id;
END;
