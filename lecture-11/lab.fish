#!/usr/bin/env fish
# Source this file: source ./lab.fish

set -g LAB_ROOT (cd (dirname (status --current-filename)); and pwd -P)
set -g LAB_BUCKET mobility-archive-lab
set -g LAB_KEY validation-exports/2026-11-20/validations.jsonl

function lab_compose
    docker compose --project-directory "$LAB_ROOT" -f "$LAB_ROOT/compose.yaml" $argv
end

function s3
    lab_compose run --rm -T aws $argv
end

# SQL is read from stdin; additional arguments are forwarded to psql.
function sql
    lab_compose exec -T postgres psql -X -U mobility -d mobility_l11 \
        -v ON_ERROR_STOP=1 $argv
end

function show_reports
    sql -c 'SELECT report_id, row_count, supersedes, version_id, sha256 FROM reports ORDER BY report_id;'
end
