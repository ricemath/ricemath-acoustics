function test_errors()
    % Error forms preserve the C status and the fields marked present by C.
    % Copyright (c) 2026 Kevin J. Rice
end

%!test
%! cases = {{'db_from_power_ratio', {-1}, 257, 'invalid_input', 'ratio', ...
%!           'invalid input ratio: must be finite and at least 0'}, ...
%!          {'db_from_power_ratio', {0}, 2, 'no_value', '', ...
%!           'no value: the result is not a finite value of the type'}};
%! for index = 1:numel(cases)
%!     item = cases{index}; name = ['ricemath.acoustics.', item{1}];
%!     [result, err] = feval(name, item{2}{:});
%!     assert(isempty(result)); assert(err.status, item{3});
%!     assert(err.kind_name, item{4}); assert(err.field, item{5});
%!     assert(err.message, item{6}); assert(err.code, err.status);
%!     assert(err.set, 0);
%!     assert(~any(isfield(err, {'expected', 'found', 'index', ...
%!                              'expected_value', 'found_value'})));
%!     try
%!         feval(name, item{2}{:});
%!         error('test:no_error', 'expected C error');
%!     catch fault
%!         assert(fault.identifier, ['ricemath:acoustics:', err.kind_name]);
%!         assert(fault.message, err.message);
%!     end
%! end
%!test
%! [result, err] = ricemath.acoustics.wavelength(300, 100);
%! assert(result, 3); assert(isempty(err));
%! [result, err] = ricemath.acoustics.db_sum([]);
%! assert(isempty(result)); assert(err.field, 'levels');
%! [result, err] = ricemath.acoustics.wavelength([300, -1], 100);
%! assert(isempty(result)); assert(err.field, 'speed');

%!test
%! % decay_time stays withdrawn: it returns the no_value error.
%! impulse = exp(-(0:999) / 100);
%! [result, err] = ricemath.acoustics.decay_time(impulse, 1000, 1);
%! assert(isempty(result)); assert(err.kind_name, 'no_value');
