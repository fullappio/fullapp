#!/usr/bin/env python3
"""list_projects.py <designs.json>: the projects saved there (name, id, frame count)."""
import json
import sys

d = json.load(open(sys.argv[1]))
print(len(d), 'projects')
for x in d:
    print('-', x.get('name'), x.get('id'), len(x.get('frames', [])), 'frames')
