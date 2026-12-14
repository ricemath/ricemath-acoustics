function [result, err, state] = decay_time_between(impulse, sample_rate, start_db, end_db, varargin)
% Custom decay time in seconds; overwrites scratch.
% Usage: result = ricemath.acoustics.decay_time_between(impulse, sample_rate, start_db, end_db)
% Input impulse: real vector.
% Input sample_rate: dimensionless scalar.
% Input start_db: dimensionless scalar.
% Input end_db: dimensionless scalar.
% Real vectors; an empty vector is allowed where the C library allows it.
% Outputs: real column vector, matrix or scalar; units described in the first help line.
% Errors: ricemath:acoustics:<C error kind>; message contains C detail.
% Copyright (c) 2026 Kevin J. Rice

    [result, err, state] = ricemath_acoustics_call(nargout, 'decay_time_between', impulse, sample_rate, start_db, end_db, varargin{:});
end
