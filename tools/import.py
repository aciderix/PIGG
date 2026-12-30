"""Retry once on a Godot headless editor shutdown crash, then fail normally."""
from pathlib import Path
import subprocess
import sys
import signal


def import_project(executable, project):
    command = [executable,'--headless','--path',str(project),'--import']
    result = subprocess.run(command)
    if result.returncode == -signal.SIGABRT:
        result = subprocess.run(command)
    result.check_returncode()


if __name__ == '__main__':
    import_project(sys.argv[1],Path(sys.argv[2]))
