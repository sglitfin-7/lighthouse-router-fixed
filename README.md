# lighthouse-router-fixed

A minimal, stable, and dependency-clean version of the Lighthouse Router.

This fork removes broken upstream logic, recursion traps, and missing return types.
It provides:

- deterministic graph building
- safe quoting
- BFS cycle search
- no panics
- no generics hell
- no `?` operator issues

Designed for Hydra-4.
