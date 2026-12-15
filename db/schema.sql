-- This file is auto-generated from the current state of the database. Instead
-- of editing this file, please use the migrations feature of Nails to
-- incrementally modify your database, and then regenerate this schema definition.
--
-- Schema version: 20261215164614

CREATE TABLE "categories" ("id" integer PRIMARY KEY AUTOINCREMENT NOT NULL, "name" varchar, "created_at" datetime(6) NOT NULL, "updated_at" datetime(6) NOT NULL);

CREATE TABLE "recipes" ("id" integer PRIMARY KEY AUTOINCREMENT NOT NULL, "title" varchar, "ingredients" text, "instructions" text, "created_at" datetime(6) NOT NULL, "updated_at" datetime(6) NOT NULL, "category_id" integer REFERENCES "categories" ("id"));

CREATE TABLE "schema_migrations" ("version" varchar NOT NULL PRIMARY KEY);

CREATE INDEX "index_recipes_on_category_id" ON "recipes" ("category_id");

