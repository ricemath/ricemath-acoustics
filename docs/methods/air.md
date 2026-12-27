# Methods of the functions of `air`

Each section says what the function calculates, the equation, the steps of the code, the range and errors, and the source or derivation.

## speed_of_sound_air

Speed of sound of dry air, m/s.

Equation: c = sqrt(gamma R T / M), gamma = 1.4, R = 8.314462618 J/(mol K), M = 0.0289645 kg/mol, T in K.

Steps: K_C = gamma R / M, rounded to the type; c = sqrt(K_C T).

Range and errors: T finite and > 0; NoValue when not finite.

Derivation: a sound wave is a small change of the state of the gas that is so fast that no heat flows, so p rho^-gamma = constant (adiabatic). Take the differential: dp / p = gamma d rho / rho, so c^2 = dp / d rho = gamma p / rho. Put the ideal gas rho = p M / (R T) (see air_density): c^2 = gamma R T / M, thus c = sqrt(K_C T) with K_C = gamma R / M, as the code does. That dp / d rho is the speed of the wave: linearise rho dv/dt = -dp/dx and d rho/dt = -rho dv/dx, with dp = c^2 d rho; then p_tt = c^2 p_xx, a wave with speed c.

Constants: gamma = 1.4 is the model value for a diatomic gas with 5 degrees of freedom, c_p / c_v = (7/2) / (5/2); M = 0.0289645 kg/mol as in air_density. Both are inputs of the model; no source was read for the numbers.

## air_density

Density of dry air, kg/m^3.

Equation: rho = p M / (R T), ideal gas.

Steps: K_RHO = M / R; rho = p K_RHO / T.

Range and errors: T and p finite and > 0.

Derivation: start from the ideal gas law p V = n R T. The mass of the gas is m = n M, so rho = m / V = n M / V. Replace n / V by p / (R T): rho = p M / (R T). In the code K_RHO = M / R and rho = p K_RHO / T. The units are Pa (kg/mol) / ((J/(mol K)) K) = kg/m^3.

Constants: R = 8.314462618 J/(mol K) and M = 0.0289645 kg/mol (mean molar mass of dry air) are inputs of the model of this repository, as is gamma = 1.4 in the two sections below. No source was read for the values; they are model constants, not a result of this derivation.

## characteristic_impedance_air

Characteristic impedance of dry air, rayl.

Equation: Z = rho c = p sqrt(gamma M / (R T)).

Steps: K_Z = gamma M / R; Z = p sqrt(K_Z / T).

Range and errors: T and p finite and > 0.

Derivation: for a plane wave p = f(x - c t) the momentum equation rho dv/dt = -dp/dx gives rho (-c) v' = -p' with v' and p' the derivatives of the profile, so v = p / (rho c) and the ratio p / v = rho c. With rho from air_density and c from speed_of_sound_air: rho c = (p M / (R T)) sqrt(gamma R T / M) = p sqrt(gamma M^2 R T / (M R^2 T^2)) = p sqrt(gamma M / (R T)). In the code K_Z = gamma M / R and Z = p sqrt(K_Z / T). The constants gamma = 1.4 and M = 0.0289645 kg/mol are inputs of the model (see speed_of_sound_air).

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
