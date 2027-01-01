"""The user rule for test runs: only named tests that cover the change run outside a release.

Used by slot-build.py and build-host.py. The release suite builds with --no-run and is not affected.
"""

RULE = ("user rule: run only named tests that cover the change, for example MODULE::TEST; "
        "all tests are only for a release (--no-run and --list are allowed)")

CARGO_VALUES = {"-p", "--package", "--exclude", "--bin", "--example", "--test", "--bench", "-F", "--features", "-j", "--jobs",
                "--profile", "--target", "--target-dir", "--manifest-path", "--lockfile-path", "--message-format", "--color",
                "--config", "-Z", "-C"}
PROGRAM_VALUES = {"--skip", "--test-threads", "--logfile", "--format", "--color", "--shuffle-seed", "-Z"}


def positional(arguments, with_value):
    """The arguments that are neither options nor values of options."""
    found, is_value = [], False
    for argument in arguments:
        if is_value:
            is_value = False
        elif argument.startswith("-"):
            is_value = argument in with_value
        else:
            found.append(argument)
    return found


def refusal(cargo):
    """The text of the refusal when `cargo` runs tests without a name, else None. `MODULE::` is a whole module, not a name."""
    split = cargo.index("--") if "--" in cargo else len(cargo)
    own, program = cargo[1:split], cargo[split + 1:]
    words = [word for word in positional(own, CARGO_VALUES) if not word.startswith("+")]
    if words[:1] not in (["test"], ["t"]) or "--no-run" in own or "--list" in program:
        return None
    names = words[1:] + positional(program, PROGRAM_VALUES)
    return None if names and not any(name.endswith(":") for name in names) else RULE
