"""Read a layout as Steam exports it (VDF) into the shape of the repository's JSON. For reference files only:
the layouts themselves are JSON first, and tools/convert_vdf.mjs writes their VDFs."""
import re

TOKEN = re.compile(r'"((?:[^"\\]|\\.)*)"|([{}])')


def read(text):
    """{"controller_mappings": {...}}; a key that repeats is a list of its values, in order."""
    root = {}
    stack, key = [root], None
    for string, brace in ((m.group(1), m.group(2)) for m in TOKEN.finditer(text)):
        if brace == "}":
            stack.pop()
        elif key is None and brace is None:
            key = string
        else:
            value = {} if brace == "{" else string
            here = stack[-1]
            if key in here:
                here[key] = (here[key] if isinstance(here[key], list) else [here[key]]) + [value]
            else:
                here[key] = value
            if brace == "{":
                stack.append(value)
            key = None
    if len(stack) != 1 or key is not None:
        raise ValueError("not a whole VDF file")
    return root
