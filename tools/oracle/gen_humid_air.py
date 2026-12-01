"""Generate humid air fixture tables with independent mpmath and numpy routes."""
import argparse
import datetime
import pathlib
import platform

import mpmath as mp
import numpy as np
import scipy

ROOT = pathlib.Path(__file__).resolve().parents[2]
FUNCTIONS = ("molar_mass_humid_air", "heat_capacity_ratio_humid_air", "speed_of_sound_humid_air", "humid_air_density")
AIR, WATER, GAS = mp.mpf("0.0289645"), mp.mpf("0.01801528"), mp.mpf("8.314462618")

def oracle(fn, a):
    h = a[-1]
    mass = AIR + h * (WATER - AIR)
    gamma = 1 + 2 / (5 + h)
    if fn == FUNCTIONS[0]: return mass
    if fn == FUNCTIONS[1]: return gamma
    if fn == FUNCTIONS[2]: return mp.sqrt(gamma * GAS * a[0] / mass)
    return a[1] * mass / (GAS * a[0])

def mirror(dtype, fn, a):
    d = dtype
    h = d(a[-1]); mass = d(d(float(AIR)) + h * d(float(WATER - AIR)))
    gamma = d(d(1) + d(2) / d(d(5) + h))
    if fn == FUNCTIONS[0]: return mass
    if fn == FUNCTIONS[1]: return gamma
    if fn == FUNCTIONS[2]: return d(np.sqrt(d(gamma * d(float(GAS)) * d(a[0]) / mass)))
    return d(d(a[1] * mass) / d(d(float(GAS)) * d(a[0])))

def derivative_scale(fn, args, out):
    h=args[-1]; mass=AIR+h*(WATER-AIR); gamma=1+2/(5+h)
    if fn == FUNCTIONS[0]: return abs(out)+abs(h*(WATER-AIR))
    if fn == FUNCTIONS[1]: return abs(out)+abs(h*(-2/(5+h)**2))
    if fn == FUNCTIONS[2]: return abs(out)+abs(out*h*(1/(gamma*(5+h)**2)-(WATER-AIR)/(2*mass)))+abs(out/2)
    return abs(out)+abs(out*h*(WATER-AIR)/mass)+abs(out)+abs(out)

def records(dtype):
    rows=[]
    for fn in FUNCTIONS:
        args_set=[]
        for h in [0, .01, .2, .5, .9, 1]:
            for temp in ([200] if fn in FUNCTIONS[:2] else [200, 293.15, 400]):
                for pressure in ([50000] if fn in FUNCTIONS[:2] else [50000, 101325, 200000]):
                    if fn in FUNCTIONS[:2]: args_set.append([mp.mpf(str(h))])
                    elif fn == FUNCTIONS[2]: args_set.append([mp.mpf(str(temp)), mp.mpf(str(h))])
                    else: args_set.append([mp.mpf(str(temp)), mp.mpf(str(pressure)), mp.mpf(str(h))])
        if fn in FUNCTIONS[:2]:
            args_set += [[mp.mpf("-0.01")], [mp.mpf("1.01")]]
        elif fn == FUNCTIONS[2]:
            args_set += [[mp.mpf("200"), mp.mpf("-0.01")], [mp.mpf("200"), mp.mpf("1.01")]]
        else:
            args_set += [[mp.mpf("200"), mp.mpf("50000"), mp.mpf("-0.01")], [mp.mpf("200"), mp.mpf("50000"), mp.mpf("1.01")]]
        for a in args_set:
            fnargs=a
            err="InvalidInput:vapour_fraction" if a[-1]<0 or a[-1]>1 else "-"
            o=mp.mpf("nan") if err!="-" else oracle(fn,fnargs)
            if err!="-":
                rows.append((fn,"-","-",err,"-","-","-","-")); continue
            vals=[dtype(str(v)) for v in fnargs]
            y=mirror(dtype,fn,vals)
            eps=np.finfo(dtype).eps
            scale=derivative_scale(fn,fnargs,o)
            ratio=abs(mp.mpf(str(float(y)))-o)/(mp.mpf(str(eps))*scale) if scale else mp.mpf(0)
            k=max(16,2**int(mp.ceil(mp.log(max(mp.mpf(1),ratio*4),2))))
            x=float(mirror(np.float64,fn,[np.float64(float(v)) for v in fnargs]))
            rows.append((fn,"-",";".join(mp.nstr(v,17) for v in fnargs),"-",mp.nstr(o,18),mp.nstr(scale,18),str(int(k)),repr(x)))
    return rows

def write(path, dtype, date):
    mp.mp.dps=60
    header=[f"# generator gen_humid_air.py v1; mpmath {mp.__version__}; numpy {np.__version__}; scipy {scipy.__version__}; date {date}; precision 60 digits",
            "# bound: |y-o| <= k eps scale; scale includes |o| and first-order input rounding sensitivity; X is numpy float64",
            "function\tvariant\targs\terror\to\tscale\tk\tx"]
    lines=[]
    for fn,var,args,err,o,scale,k,x in records(dtype):
        lines.append("\t".join((fn,var,args,err,o,scale,k,x)))
    path.write_text("\n".join(header+lines)+"\n",encoding="utf-8")

def main():
    p=argparse.ArgumentParser(); p.add_argument("--date",default=datetime.date.today().isoformat()); a=p.parse_args()
    write(ROOT/"tests/data/humid_air.tsv",np.float64,a.date)
    write(ROOT/"tests/data/humid_air_f32.tsv",np.float32,a.date)
if __name__=="__main__": main()
