ALTER TABLE feedback ADD COLUMN done INTEGER NOT NULL DEFAULT 0;
CREATE INDEX feedback_done ON feedback (done, id);
CREATE INDEX feedback_at ON feedback (at);
