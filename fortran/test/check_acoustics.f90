! Tests of the Fortran binding. Part 1 replays the rows of tests/fixtures/values.tsv
! (scalar functions); part 2 checks the array functions against the C library results;
! part 3 checks that rejected input gives a status and the program goes on.
! Run from the folder fortran/ (fpm test does this).
program check_acoustics
  use, intrinsic :: iso_c_binding
  use ricemath_acoustics
  implicit none
  integer :: failures = 0, replayed = 0
  real(c_double), parameter :: eps = 2.0_c_double**(-52)

  call replay_fixtures('../tests/fixtures/values.tsv')
  call replay_whole_task()
  call check_arrays()
  call check_errors()
  print '(a,i0,a,i0,a)', 'replayed ', replayed, ' fixture rows, ', failures, ' failures'
  if (failures > 0) error stop 1
  print '(a)', 'FORTRAN TESTS OK'

contains

  ! Given generated whole-task rows, when bound through C, all record fields match.
  subroutine replay_whole_task()
    use, intrinsic :: ieee_arithmetic, only: ieee_value, ieee_quiet_nan
    character(len=2048) :: line
    character(len=256) :: fields(10)
    real(c_double) :: levels(32), ref, dist, want
    type(ra_level_at_distance) :: got
    integer(c_int32_t) :: st
    integer :: u, ios, start, i, column, n, rows
    integer(c_size_t) :: loudest
    open(newunit=u, file='../tests/data/whole_task.tsv', status='old', action='read')
    rows = 0
    do
      read(u, '(a)', iostat=ios) line
      if (ios /= 0) exit
      if (line(1:1) == '#' .or. index(line, 'function') == 1) cycle
      column = 1
      start = 1
      fields = ''
      do i = 1, len_trim(line) + 1
        if (i <= len_trim(line)) then
          if (line(i:i) /= achar(9)) cycle
        end if
        fields(column) = line(start:i-1)
        column = column + 1
        start = i + 1
      end do
      line = fields(2)
      n = 1
      do i = 1, len_trim(line)
        if (line(i:i) == ';') then
          line(i:i) = ' '
          n = n + 1
        end if
      end do
      read(line, *) levels(1:n)
      read(fields(3), *) ref
      read(fields(4), *) dist
      call level_sum_and_distance(levels(1:n), ref, dist, got, st)
      if (st /= RA_OK) then
        call fail('whole task status')
        cycle
      end if
      read(fields(5), *) want
      call check_close('level_sum', got%level_sum, want, 1e-9_c_double * max(1.0_c_double, abs(want)))
      read(fields(6), *) want
      call check_close('attenuation', got%attenuation, want, 1e-9_c_double * max(1.0_c_double, abs(want)))
      read(fields(7), *) want
      call check_close('level', got%level, want, 1e-9_c_double * max(1.0_c_double, abs(want)))
      read(fields(8), *) loudest
      if (got%loudest /= loudest) call fail('first loudest index')
      read(fields(9), *) want
      call check_close('above_loudest', got%above_loudest, want, 1e-9_c_double * max(1.0_c_double, abs(want)))
      rows = rows + 1
    end do
    close(u)
    if (rows == 0) call fail('no whole task rows')
    call level_sum_and_distance(levels(1:0), 1.0_c_double, 1.0_c_double, got, st)
    if (error_kind(st) /= RA_INVALID_INPUT) call fail('empty whole task levels')
    levels(1) = ieee_value(0.0_c_double, ieee_quiet_nan)
    call level_sum_and_distance(levels(1:1), 1.0_c_double, 1.0_c_double, got, st)
    if (error_kind(st) /= RA_INVALID_INPUT) call fail('nonfinite whole task levels')
    levels(1) = 60.0_c_double
    call level_sum_and_distance(levels(1:1), 0.0_c_double, 1.0_c_double, got, st)
    if (error_kind(st) /= RA_INVALID_INPUT) call fail('zero reference distance')
    call level_sum_and_distance(levels(1:1), 1.0_c_double, -1.0_c_double, got, st)
    if (error_kind(st) /= RA_INVALID_INPUT) call fail('negative distance')
  end subroutine

  subroutine fail(msg)
    character(len=*), intent(in) :: msg
    failures = failures + 1
    print '(a)', 'FAIL: '//msg
  end subroutine

  subroutine check_close(name, got, want, tol)
    character(len=*), intent(in) :: name
    real(c_double), intent(in) :: got, want, tol
    if (.not. (abs(got - want) <= tol)) then
      call fail(name//' got '//num(got)//' want '//num(want))
    end if
  end subroutine

  function num(x) result(s)
    real(c_double), intent(in) :: x
    character(len=:), allocatable :: s
    character(len=40) :: b
    write (b, '(es24.16)') x
    s = trim(adjustl(b))
  end function

  ! Split text at a separator character into numbers.
  subroutine split_numbers(text, sep, vals, n)
    character(len=*), intent(in) :: text
    character(len=1), intent(in) :: sep
    real(c_double), intent(out) :: vals(:)
    integer, intent(out) :: n
    integer :: start, p
    n = 0
    start = 1
    do
      p = index(text(start:), sep)
      n = n + 1
      if (p == 0) then
        read (text(start:), *) vals(n)
        exit
      end if
      read (text(start:start + p - 2), *) vals(n)
      start = start + p
    end do
  end subroutine

  subroutine replay_fixtures(path)
    character(len=*), intent(in) :: path
    character(len=8192) :: line
    character(len=8192) :: args
    character(len=64) :: fname, variant, err, ocol, scol, kcol
    integer :: u, ios, n
    real(c_double) :: a(16), o, scale, k, y
    integer(c_int32_t) :: status, idx
    u = 21
    open (unit=u, file=path, status='old', action='read', iostat=ios)
    if (ios /= 0) return
    do
      read (u, '(a)', iostat=ios) line
      if (ios /= 0) exit
      if (len_trim(line) == 0 .or. line(1:1) == '#') cycle
      if (line(1:9) == 'function'//char(9)) cycle
      call fields(line, fname, variant, args, err, ocol, scol, kcol)
      select case (trim(fname))
      case ('db_from_power_ratio', 'db_from_amplitude_ratio', 'power_ratio_from_db', &
            'amplitude_ratio_from_db', 'db_difference', 'speed_of_sound_air', 'air_density', &
            'characteristic_impedance_air', 'wavelength', 'mass_law_normal', 'mass_law_diffuse', &
            'critical_frequency', 'a_weighting', 'c_weighting', 'exact_centre_frequency', &
            'sabine_reverberation_time', 'eyring_reverberation_time', 'band_index', &
            'frequency_weighting', 'exposure_level_from_leq')
        call split_numbers(trim(args), ';', a, n)
        status = -1
        y = 0
        call call_scalar(trim(fname), trim(variant), a, status, y, idx)
        if (status == -1) cycle
        replayed = replayed + 1
        if (trim(err) /= '-') then
          if (status == RA_OK) call fail(trim(fname)//' accepted rejected input '//trim(args))
        else
          if (status /= RA_OK) then
            call fail(trim(fname)//' status '//num(real(status, c_double))//' for '//trim(args))
          else
            read (ocol, *) o
            read (scol, *) scale
            read (kcol, *) k
            if (trim(fname) == 'band_index') then
              if (real(idx, c_double) /= o) call fail('band_index '//trim(args))
            else
              call check_close(trim(fname)//' '//trim(args), y, o, k*eps*scale)
            end if
          end if
        end if
      end select
    end do
    close (u)
  end subroutine

  subroutine fields(line, fname, variant, args, err, ocol, scol, kcol)
    character(len=*), intent(in) :: line
    character(len=*), intent(out) :: fname, variant, args, err, ocol, scol, kcol
    character(len=8192) :: c(9)
    integer :: i, p, start
    c = ' '
    start = 1
    do i = 1, 8
      p = index(line(start:), char(9))
      if (p == 0) then
        c(i) = line(start:)
        exit
      end if
      c(i) = line(start:start + p - 2)
      start = start + p
    end do
    fname = c(1)
    variant = c(2)
    args = c(3)
    err = c(4)
    ocol = c(5)
    scol = c(7)
    kcol = c(8)
  end subroutine

  subroutine call_scalar(fname, variant, a, status, y, idx)
    character(len=*), intent(in) :: fname, variant
    real(c_double), intent(in) :: a(:)
    integer(c_int32_t), intent(out) :: status, idx
    real(c_double), intent(out) :: y
    integer(c_int32_t) :: w
    idx = 0
    y = 0
    select case (fname)
    case ('db_from_power_ratio'); call db_from_power_ratio(a(1), y, status)
    case ('db_from_amplitude_ratio'); call db_from_amplitude_ratio(a(1), y, status)
    case ('power_ratio_from_db'); call power_ratio_from_db(a(1), y, status)
    case ('amplitude_ratio_from_db'); call amplitude_ratio_from_db(a(1), y, status)
    case ('db_difference'); call db_difference(a(1), a(2), y, status)
    case ('speed_of_sound_air'); call speed_of_sound_air(a(1), y, status)
    case ('air_density'); call air_density(a(1), a(2), y, status)
    case ('characteristic_impedance_air'); call characteristic_impedance_air(a(1), a(2), y, status)
    case ('wavelength'); call wavelength(a(1), a(2), y, status)
    case ('mass_law_normal'); call mass_law_normal(a(1), a(2), a(3), y, status)
    case ('mass_law_diffuse'); call mass_law_diffuse(a(1), a(2), a(3), a(4), y, status)
    case ('critical_frequency'); call critical_frequency(a(1), a(2), a(3), a(4), a(5), y, status)
    case ('a_weighting'); call a_weighting(a(1), y, status)
    case ('c_weighting'); call c_weighting(a(1), y, status)
    case ('exact_centre_frequency'); call exact_centre_frequency(int(a(1), c_int32_t), int(a(2), c_int32_t), y, status)
    case ('sabine_reverberation_time'); call sabine_reverberation_time(a(1), a(2), a(3), a(4), y, status)
    case ('eyring_reverberation_time'); call eyring_reverberation_time(a(1), a(2), a(3), a(4), a(5), y, status)
    case ('exposure_level_from_leq'); call exposure_level_from_leq(a(1), a(2), y, status)
    case ('band_index'); call band_index(int(a(1), c_int32_t), a(2), idx, status)
    case ('frequency_weighting')
      select case (variant)
      case ('A'); w = RA_WEIGHTING_A
      case ('C'); w = RA_WEIGHTING_C
      case default; w = RA_WEIGHTING_Z
      end select
      call frequency_weighting(w, a(1), y, status)
    case default
      status = -1
    end select
  end subroutine

  subroutine check_arrays()
    real(c_double) :: y, lv(2), p(4), d(3), ar(2), co(2), sorted(5), imp(8), dec(8)
    real(c_float) :: yf
    type(ra_band) :: b
    integer :: i
    integer(c_int32_t) :: status
    real(c_double), parameter :: ten_log2 = 3.010299956639812_c_double

    lv = [80.0_c_double, 80.0_c_double]
    call db_sum(lv, y, status)
    if (status /= RA_OK) call fail('db_sum status')
    call check_close('db_sum', y, 80.0_c_double + ten_log2, 1.0e-12_c_double)
    call db_mean(lv, y, status)
    call check_close('db_mean', y, 80.0_c_double, 1.0e-12_c_double)

    ! equal pressures: the equivalent level is the level of one pressure
    p = 2.0e-5_c_double
    call equivalent_level(p, 2.0e-5_c_double, y, status)
    call check_close('equivalent_level', y, 0.0_c_double, 1.0e-12_c_double)
    call peak_level(p, 2.0e-5_c_double, y, status)
    call check_close('peak_level', y, 0.0_c_double, 1.0e-12_c_double)

    ar = [10.0_c_double, 30.0_c_double]
    co = [0.5_c_double, 0.1_c_double]
    call absorption_area(ar, co, y, status)
    call check_close('absorption_area', y, 8.0_c_double, 1.0e-12_c_double)
    call mean_absorption_coefficient(ar, co, y, status)
    call check_close('mean_absorption_coefficient', y, 0.2_c_double, 1.0e-12_c_double)

    sorted = [50.0_c_double, 70.0_c_double, 60.0_c_double, 90.0_c_double, 80.0_c_double]
    call exceedance_level(sorted, 20.0_c_double, y, status)
    if (status /= RA_OK) call fail('exceedance_level status')

    call exact_centre_frequency(1, 0, y, status)
    call check_close('exact_centre_frequency', y, 1000.0_c_double, 1.0e-9_c_double)
    call band_edges(1, 0, b, status)
    if (status /= RA_OK) call fail('band_edges status')
    call check_close('band_edges centre', b%centre, 1000.0_c_double, 1.0e-9_c_double)
    if (.not. (b%lower < b%centre .and. b%centre < b%upper)) call fail('band_edges order')

    imp = [(exp(-0.5_c_double*real(i, c_double)), i=0, 7)]
    call schroeder_decay(imp, dec, status)
    if (status /= RA_OK) call fail('schroeder_decay status')
    call check_close('schroeder_decay start', dec(1), 0.0_c_double, 1.0e-9_c_double)
    call centre_time(imp, 1000.0_c_double, y, status)
    if (status /= RA_OK .or. y <= 0.0_c_double) call fail('centre_time')

    d = [1.0_c_double, 2.0_c_double, 3.0_c_double]
    call mean_free_path(100.0_c_double, 130.0_c_double, y, status)
    call check_close('mean_free_path', y, 4.0_c_double*100.0_c_double/130.0_c_double, 1.0e-12_c_double)

    ! single precision variant
    call db_from_power_ratio_f32(2.0, yf, status)
    if (status /= RA_OK .or. abs(yf - 3.0103) > 1.0e-3) call fail('db_from_power_ratio_f32')

    if (len(version()) == 0) call fail('version text empty')
    if (error_kind_name(RA_INVALID_INPUT) /= 'invalid_input') call fail('error_kind_name '//error_kind_name(RA_INVALID_INPUT))
  end subroutine

  subroutine check_errors()
    real(c_double) :: y, empty(0), neg(2)
    type(ra_band) :: bedge
    integer(c_int32_t) :: status
    y = -1.0_c_double
    call wavelength(0.0_c_double, 1000.0_c_double, y, status)
    if (status == RA_OK) call fail('wavelength accepted speed 0')
    if (error_kind(status) /= RA_INVALID_INPUT) call fail('wavelength kind')
    call db_from_power_ratio(0.0_c_double, y, status)
    if (status == RA_OK) call fail('db_from_power_ratio accepted 0')
    call db_sum(empty, y, status)
    if (status == RA_OK) call fail('db_sum accepted an empty array')
    neg = [1.0_c_double, -1.0_c_double]
    call absorption_area(neg, neg, y, status)
    if (status == RA_OK) call fail('absorption_area accepted a negative area')
    call frequency_weighting(99, 1000.0_c_double, y, status)
    if (status == RA_OK) call fail('frequency_weighting accepted weighting 99')
    call band_edges(0, 0, bedge, status)
    if (status == RA_OK) call fail('band_edges accepted fraction 0')
    ! the program is still running: a good call works after the bad ones
    call wavelength(343.0_c_double, 1000.0_c_double, y, status)
    call check_close('wavelength after error', y, 0.343_c_double, 1.0e-12_c_double)
  end subroutine

end program check_acoustics
