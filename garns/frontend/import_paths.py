"""Portable spelling rules for authored GARNS import filenames."""


def import_path_error(path):
    """Validate the decoded filename, independently of host filesystem paths."""
    if "\\" in path:
        return "import paths must use forward slashes; backslashes are not allowed"
    return None
