# Methods of the functions of `air`

Each section says what the function calculates, the equation, the steps of the code, the range and errors, and the source or derivation.

## speed_of_sound_air

Speed of sound of dry air, m/s.

Equation: c = sqrt(gamma R T / M), gamma = 1.4, R = 8.314462618 J/(mol K), M = 0.0289645 kg/mol, T in K.

Steps: K_C = gamma R / M, rounded to the type; c = sqrt(K_C T).

Range and errors: T finite and > 0; NoValue when not finite.

Source: none read.

## air_density

Density of dry air, kg/m^3.

Equation: rho = p M / (R T), ideal gas.

Steps: K_RHO = M / R; rho = p K_RHO / T.

Range and errors: T and p finite and > 0.

Source: none read.

## characteristic_impedance_air

Characteristic impedance of dry air, rayl.

Equation: Z = rho c = p sqrt(gamma M / (R T)).

Steps: K_Z = gamma M / R; Z = p sqrt(K_Z / T).

Range and errors: T and p finite and > 0.

Source: none read.

## wavelength

Wavelength of a frequency at a speed of sound.

Equation: lambda = c / f (m for m/s and Hz).

Steps: speed / frequency.

Range and errors: speed and frequency finite and > 0; NoValue when not finite.

Source: the definition of the wavelength, stated here.

## molar_mass_humid_air

Mean molar mass of air with a water vapour mole fraction.

Steps: the mole-fraction mean of the molar masses of dry air and of water vapour, as the code does.

Range and errors: vapour_fraction finite, 0 to 1.

Source: derived in this repository; the derivation is not written yet.

## heat_capacity_ratio_humid_air

Ratio of specific heats of the ideal humid air mixture.

Steps: as the code does for the ideal mixture of dry air and vapour.

Range and errors: vapour_fraction finite, 0 to 1.

Source: derived in this repository; the derivation is not written yet.

## speed_of_sound_humid_air

Speed of sound in humid air, m/s.

Steps: sqrt(gamma_mix R T / M_mix) with the two functions above.

Range and errors: temperature finite and > 0; vapour_fraction finite, 0 to 1.

Source: derived in this repository; the derivation is not written yet.

## humid_air_density

Density of humid air, kg/m^3.

Steps: p M_mix / (R T), ideal gas.

Range and errors: temperature and pressure finite and > 0; vapour_fraction finite, 0 to 1.

Source: derived in this repository; the derivation is not written yet.
