"""Migrate complete Garns documentation fences with the control grammar."""
import argparse
from pathlib import Path
import re
from lark.exceptions import LarkError
from tools.migrate_lalr_source import control_parser,migrate_source

def main():
 cli=argparse.ArgumentParser();cli.add_argument('paths',type=Path,nargs='+');cli.add_argument('--write',action='store_true');args=cli.parse_args();parser=control_parser()
 for path in args.paths:
  text=path.read_text(encoding='utf-8');changes=[];pending=0
  for match in re.finditer(r'(?m)^```garns[^\n]*\n(.*?)^```',text,re.S):
   source=match.group(1)
   try:migrated,markers=migrate_source(source,parser)
   except (LarkError,ValueError):pending+=1;continue
   if markers:changes.append((match.start(1),match.end(1),migrated))
  for start,end,replacement in reversed(changes):text=text[:start]+replacement+text[end:]
  print(f'{path}: {len(changes)} migrated fences; {pending} require explicit review')
  if args.write and changes:path.write_text(text,encoding='utf-8',newline='\n')
if __name__=='__main__':main()
