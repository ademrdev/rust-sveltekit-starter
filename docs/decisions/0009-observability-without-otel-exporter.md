---
title: 0009. Observability via tracing, no OpenTelemetry exporter yet
kind: adr
status: accepted
created: 2026-12-31
updated: 2026-12-31
---

# ADR 0009: Observability via tracing, no OpenTelemetry exporter yet


## Context

Rule six requires structured logs, OpenTelemetry traces, metrics where
genuinely useful, health/readiness endpoints, correlation IDs, and spans at
boundaries. A full OpenTelemetry SDK + OTLP exporter stack is a large
dependency and configuration surface (endpoint, sampling, resource
attributes) that most projects starting from this template do not yet have a
collector for.

## Decision

Instrument with `tracing` from day one: JSON structured logs to stdout, a
span per HTTP request carrying method, path and correlation ID, the
correlation ID echoed in the `x-correlation-id` response header and in
problem+json error bodies, errors logged once at the boundary, and
`/health` + `/ready` endpoints. Do not ship an OpenTelemetry exporter or a
metrics endpoint in the template.

`tracing` spans are the OpenTelemetry-compatible instrumentation layer:
adding export later is a subscriber change in the binaries
(`tracing-opentelemetry` + an OTLP exporter), not a re-instrumentation of
the codebase.

## Consequences

- The template runs anywhere with logs a platform can collect as-is; no
  collector is required to get value from the instrumentation.
- A project that needs distributed tracing adds the exporter in its
  composition roots and sets the endpoint via configuration; domain,
  application and adapter code does not change.
- Metrics remain "where genuinely useful": add them at the boundary that
  needs them rather than exporting a default set nobody reads.
