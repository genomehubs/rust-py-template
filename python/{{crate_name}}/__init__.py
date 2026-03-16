"""{{project-description}}

This package exposes the core Rust library as a Python module. The compiled
Rust extension is imported here; see ``{{crate_name}}.pyi`` for type signatures
of all exported symbols.
"""

from .{{crate_name}} import gc_content

__all__ = ["gc_content"]
