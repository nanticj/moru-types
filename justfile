# Verb interface. Common recipes come from the moru common rules
# (.moru/scripts/moru.just, generated); repository-specific recipes go below.
# `just verify` is the gate for "done"; it also runs a `verify-local`
# recipe defined here, if there is one.

import '.moru/scripts/moru.just'

# List recipes
default:
    @just --list
