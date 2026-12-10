#!/usr/bin/env python3
"""Sequential three-component base-100 versions, deliberately not SemVer."""
import re
import subprocess

def next_version(tags):
    numbers=[]
    for tag in tags:
        if not re.fullmatch(r'v\d+\.\d+\.\d+',tag):
            continue
        parts=list(map(int,tag[1:].split('.')))
        if any(n>99 for n in parts) or tag!='v'+'.'.join(map(str,parts)):
            raise ValueError(f'Noncanonical release tag: {tag}')
        numbers.append(parts[0]*10000+parts[1]*100+parts[2])
    number=max(numbers,default=0)+1
    if number>=1000000:
        raise ValueError('Release sequence exhausted at v99.99.99')
    return f'v{number//10000}.{number//100%100}.{number%100}'

if __name__=='__main__':
    tags=subprocess.check_output(['git','tag','--list'],text=True).splitlines()
    print(next_version(tags))
