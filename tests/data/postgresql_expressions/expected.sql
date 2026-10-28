CREATE SCHEMA IF NOT EXISTS "public";

CREATE TABLE "public"."Rows" (
  "Id" numeric NOT NULL,
  "label" text NOT NULL,
  PRIMARY KEY ("Id")
);

ALTER TABLE "public"."Rows" ADD CONSTRAINT "label_length" CHECK (((char_length("label") > 3::numeric)));
