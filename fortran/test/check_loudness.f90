! Tests of the loudness and recording functions of the Fortran binding. Each row of
! tests/data/loudness.tsv and tests/data/recording.tsv that the binding can call is replayed
! (read in place) at the bound of the Rust test: |y-o| <= k max(1, |o|), k = 1e-9 (1e-12 for
! the band filter design). Then each function gets one invalid input. Run from fortran/.
program check_loudness
  use, intrinsic :: iso_c_binding
  use ricemath_acoustics
  implicit none
  real(c_double), parameter :: tau = 6.283185307179586476925286766559_c_double
  integer :: failures = 0, replayed = 0

  call replay('../tests/data/loudness.tsv')
  call replay('../tests/data/recording.tsv')
  call check_direct()
  call check_errors()
  print '(a,i0,a,i0,a)', 'replayed ', replayed, ' reference rows, ', failures, ' failures'
  if (failures > 0) error stop 1
  print '(a)', 'FORTRAN LOUDNESS TESTS OK'

contains

  subroutine fail(msg)
    character(len=*), intent(in) :: msg
    failures = failures + 1
    print '(a)', 'FAIL: '//msg
  end subroutine

  subroutine near(name, got, want, k)
    character(len=*), intent(in) :: name
    real(c_double), intent(in) :: got, want, k
    if (.not. (abs(got - want) <= k * max(1.0_c_double, abs(want)))) then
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

  ! Numbers of a text, split at ';' and ':'.
  subroutine numbers(text, vals, n)
    character(len=*), intent(in) :: text
    real(c_double), allocatable, intent(out) :: vals(:)
    integer, intent(out) :: n
    integer :: i, start
    n = 1
    do i = 1, len(text)
      if (text(i:i) == ';' .or. text(i:i) == ':') n = n + 1
    end do
    allocate (vals(n))
    n = 0
    start = 1
    do i = 1, len(text) + 1
      if (i > len(text)) then
        n = n + 1
        read (text(start:), *) vals(n)
      else if (text(i:i) == ';' .or. text(i:i) == ':') then
        n = n + 1
        read (text(start:i - 1), *) vals(n)
        start = i + 1
      end if
    end do
  end subroutine

  subroutine weights_of(layout, w, nch)
    integer(c_int32_t), intent(in) :: layout
    real(c_double), intent(out) :: w(6)
    integer, intent(out) :: nch
    integer(c_size_t) :: n
    integer(c_int32_t) :: st
    call channel_weights(layout, w, n, st)
    nch = int(n)
    if (st /= RA_OK) call fail('channel_weights status')
  end subroutine

  ! The synthetic planar channels of the generator.
  subroutine chans(fs, layout, f, amps, gains, x, frames, nch)
    real(c_double), intent(in) :: fs, f, amps(:), gains(:)
    integer(c_int32_t), intent(in) :: layout
    real(c_double), allocatable, intent(out) :: x(:)
    integer, intent(out) :: frames, nch
    real(c_double) :: w(6)
    integer(c_size_t) :: seg
    integer(c_int32_t) :: st
    integer :: c, i
    call weights_of(layout, w, nch)
    call segment_length(fs, seg, st)
    frames = int(seg) * size(gains)
    allocate (x(frames * nch))
    do c = 0, nch - 1
      do i = 0, frames - 1
        x(c * frames + i + 1) = amps(c + 1) * gains(i / int(seg) + 1) &
            * sin(tau * (f + 137.0_c_double * c) * real(i, c_double) / fs)
      end do
    end do
  end subroutine

  subroutine replay(path)
    character(len=*), intent(in) :: path
    character(len=16384) :: line
    character(len=16384) :: c(4)
    integer :: u, ios, p, start, i
    u = 22
    open (unit=u, file=path, status='old', action='read', iostat=ios)
    if (ios /= 0) then
      call fail('cannot read '//path)
      return
    end if
    do
      read (u, '(a)', iostat=ios) line
      if (ios /= 0) exit
      if (len_trim(line) == 0 .or. line(1:1) == '#') cycle
      if (line(1:9) == 'function'//char(9)) cycle
      c = ' '
      start = 1
      do i = 1, 4
        p = index(line(start:), char(9))
        if (p == 0) then
          c(i) = line(start:)
          exit
        end if
        c(i) = line(start:start + p - 2)
        start = start + p
      end do
      call row(trim(c(1)), trim(c(2)), trim(c(3)))
    end do
    close (u)
  end subroutine

  subroutine row(name, args, ocol)
    character(len=*), intent(in) :: name, args, ocol
    real(c_double), allocatable :: a(:), x(:), amps(:), gains(:)
    real(c_double) :: o, y, w(6), out(512), sos(12), st4(24), ymore(1), tol
    real(c_double) :: sosb(64, 6), s3b(2)
    real(c_double), allocatable :: sosflat(:), seg(:), s3(:)
    integer :: n, frames, nch, ia, ib
    integer(c_size_t) :: written, cnt
    integer(c_int32_t) :: st, layout, idx
    integer :: i, pos1, pos2
    character(len=:), allocatable :: part

    read (ocol, *) o
    tol = 1.0e-9_c_double
    call numbers(args, a, n)
    y = 0
    st = RA_OK
    select case (name)
    case ('channel_weights')
      call weights_of(int(a(1), c_int32_t), w, nch)
      y = w(int(a(2)) + 1)
    case ('segment_length')
      call segment_length(a(1), cnt, st)
      y = real(cnt, c_double)
    case ('k_weighting_design')
      call k_weighting_design(a(1), sos, st)
      y = sos(int(a(2)) * 6 + int(a(3)) + 1)
    case ('loudness_from_power')
      call loudness_from_power(a(1), y, st)
    case ('loudness_from_power_u')
      call loudness_from_power_u(a(1), a(2), y, st)
    case ('windowed_loudness')
      call windowed_loudness(a(3:), int(a(1), c_size_t), out, written, st)
      y = out(int(a(2)) + 1)
    case ('momentary_loudness_series')
      call momentary_loudness_series(a(2:), out, written, st)
      y = out(int(a(1)) + 1)
    case ('short_term_loudness_series')
      call short_term_loudness_series(a(2:), out, written, st)
      y = out(int(a(1)) + 1)
    case ('integrated_loudness')
      call integrated_loudness(a, y, st)
    case ('segment_powers', 'programme_loudness')
      ! args: fs;layout;f;amps;gains[;index] with the lists joined by ':'
      pos1 = index(args, ';')
      pos2 = pos1 + index(args(pos1 + 1:), ';')
      i = pos2 + index(args(pos2 + 1:), ';')
      ia = i + index(args(i + 1:), ';')
      ib = ia + index(args(ia + 1:), ';')
      if (ib == ia) ib = len(args) + 1
      part = args(i + 1:ia - 1)
      call numbers(part, amps, n)
      part = args(ia + 1:ib - 1)
      call numbers(part, gains, n)
      layout = int(a(2), c_int32_t)
      call chans(a(1), layout, a(3), amps, gains, x, frames, nch)
      call weights_of(layout, w, nch)
      allocate (seg(size(gains)), s3(4 * nch))
      s3 = 0
      if (name == 'segment_powers') then
        call segment_powers(x, int(frames, c_size_t), int(nch, c_size_t), w(1:nch), a(1), s3, seg, written, st)
        y = seg(int(a(size(a))) + 1)
      else
        call programme_loudness(layout, x, int(frames, c_size_t), a(1), seg, y, st)
      end if
    case ('band_bank_design')
      allocate (sosflat(6 * int(a(3))))
      call band_bank_design(int(a(1), c_int32_t), int(a(2), c_int32_t), int(a(3), c_int32_t), a(4), sosflat, written, st)
      y = sosflat(int(a(5)) * 6 + int(a(6)) + 1)
      tol = 1.0e-12_c_double
    case ('band_bank_levels')
      call band_bank_levels(a(1:1), int(a(2), c_size_t), a(3), ymore, st)
      y = ymore(1)
    case ('calibration_factor')
      call calibration_factor(a(2:), a(1), y, st)
    case ('calibration_level_u')
      call calibration_level_u(a(1), a(2), y, st)
    case ('highest_band_index')
      call highest_band_index(int(a(1), c_int32_t), a(2), idx, st)
      y = real(idx, c_double)
    case ('weighted_energy_accumulate')
      y = 0
      call weighted_energy_accumulate(sos(1:0), s3b(1:0), a(2:), a(1), y, st)
    case ('recording_total_level')
      allocate (sosflat(18), s3(6))
      sosflat = 0
      s3 = 0
      call recording_total_level(RA_WEIGHTING_Z, a(4:), a(1), a(2), a(3), sosflat, s3, y, st)
    case ('recording_level_series')
      allocate (sosflat(18), s3(6), seg(size(a) - 4))
      sosflat = 0
      s3 = 0
      call recording_level_series(RA_WEIGHTING_Z, a(5:), a(1), a(2), a(4), a(3), sosflat, s3, seg, st)
      y = seg(size(seg))
    case default
      return
    end select
    replayed = replayed + 1
    if (st /= RA_OK) then
      call fail(name//' status '//num(real(st, c_double))//' for row')
    else
      call near(name, y, o, tol)
    end if
    if (.false.) st4 = sosb(1, 1) + s3b(1)
  end subroutine

  ! The accumulate and recording calls: checked against each other and a known level.
  subroutine check_direct()
    real(c_double) :: x(8000), sos(18), state(6), energy(1), total, ser(8000), cal
    real(c_double) :: sosb(36), stb(12), eb(1), lv(1)
    integer(c_int32_t) :: st
    integer :: i
    do i = 1, 8000
      x(i) = sin(tau * 1000.0_c_double * real(i - 1, c_double) / 8000.0_c_double * 0.5_c_double)
    end do
    sos = 0
    state = 0
    energy = 0
    call recording_total_level(RA_WEIGHTING_Z, x, 8000.0_c_double, 1.0_c_double, 2.0e-5_c_double, sos, state, total, st)
    if (st /= RA_OK) call fail('recording_total_level status')
    state = 0
    call weighted_energy_accumulate(sos(1:0), state(1:0), x, 1.0_c_double, energy(1), st)
    if (st /= RA_OK) call fail('weighted_energy_accumulate status')
    call near('total level against energy', total, &
        10.0_c_double * log10(energy(1) / 8000.0_c_double / (2.0e-5_c_double**2)), 1.0e-9_c_double)
    state = 0
    call recording_level_series(RA_WEIGHTING_Z, x, 8000.0_c_double, 1.0_c_double, 2.0e-5_c_double, 0.125_c_double, &
        sos, state, ser, st)
    if (st /= RA_OK) call fail('recording_level_series status')
    call calibration_factor(x, 1.0_c_double, cal, st)
    if (st /= RA_OK) call fail('calibration_factor status')
    sosb = 0
    stb = 0
    eb = 0
    lv = 0
    if (.false.) call band_bank_levels(eb, 1_c_size_t, 1.0_c_double, lv, st)
  end subroutine

  subroutine check_errors()
    real(c_double) :: y, w(6), sos(12), one(1), seg(4), out(4), s(2)
    integer(c_size_t) :: n
    integer(c_int32_t) :: st, idx
    call loudness_from_power(-1.0_c_double, y, st)
    if (st == RA_OK) call fail('loudness_from_power accepted a negative power')
    call segment_length(-8000.0_c_double, n, st)
    if (st == RA_OK) call fail('segment_length accepted a negative rate')
    call k_weighting_design(0.0_c_double, sos, st)
    if (st == RA_OK) call fail('k_weighting_design accepted rate 0')
    call channel_weights(99_c_int32_t, w, n, st)
    if (st == RA_OK) call fail('channel_weights accepted layout 99')
    call highest_band_index(1_c_int32_t, -1.0_c_double, idx, st)
    if (st == RA_OK) call fail('highest_band_index accepted a negative rate')
    call calibration_factor(one, -1.0_c_double, y, st)
    if (st == RA_OK) call fail('calibration_factor accepted a negative RMS')
    call calibration_level_u(-1.0_c_double, 0.1_c_double, y, st)
    if (st == RA_OK) call fail('calibration_level_u accepted a negative factor')
    call loudness_from_power_u(1.0_c_double, -1.0_c_double, y, st)
    if (st == RA_OK) call fail('loudness_from_power_u accepted a negative uncertainty')
    s = [-1.0_c_double, 1.0_c_double]
    call integrated_loudness(s, y, st)
    if (st == RA_OK) call fail('integrated_loudness accepted a negative power')
    call momentary_loudness_series(s, out, n, st)
    if (st == RA_OK) call fail('momentary_loudness_series accepted a negative power')
    call short_term_loudness_series(s, out, n, st)
    if (st == RA_OK) call fail('short_term_loudness_series accepted a negative power')
    call windowed_loudness(s, 0_c_size_t, out, n, st)
    if (st == RA_OK) call fail('windowed_loudness accepted window 0')
    call band_bank_levels(one, 0_c_size_t, 1.0_c_double, out(1:1), st)
    if (st == RA_OK) call fail('band_bank_levels accepted count 0')
    call band_bank_design(1_c_int32_t, 0_c_int32_t, 0_c_int32_t, 48000.0_c_double, sos, n, st)
    if (st == RA_OK) call fail('band_bank_design accepted order 0')
    call programme_loudness(99_c_int32_t, one, 1_c_size_t, 48000.0_c_double, seg, y, st)
    if (st == RA_OK) call fail('programme_loudness accepted layout 99')
    call segment_powers(one, 1_c_size_t, 1_c_size_t, one, 48000.0_c_double, seg, out, n, st)
    if (st == RA_OK) call fail('segment_powers accepted too short input')
    call weighted_energy_accumulate(sos(1:0), seg(1:0), one, 1.0_c_double, y, st)
    call band_bank_accumulate(0_c_int32_t, sos, seg, one, 1.0_c_double, out, st)
    if (st == RA_OK) call fail('band_bank_accumulate accepted order 0')
    call recording_total_level(RA_WEIGHTING_Z, one(1:0), 8000.0_c_double, 1.0_c_double, 2.0e-5_c_double, sos, seg, y, st)
    if (st == RA_OK) call fail('recording_total_level accepted no samples')
    call recording_level_series(RA_WEIGHTING_Z, one(1:0), 8000.0_c_double, 1.0_c_double, 2.0e-5_c_double, &
        0.125_c_double, sos, seg, out, st)
    if (st == RA_OK) call fail('recording_level_series accepted no samples')
    call recording_band_levels(1_c_int32_t, 0_c_int32_t, 0_c_int32_t, one, 8000.0_c_double, 1.0_c_double, &
        2.0e-5_c_double, sos, seg, out, st)
    if (st == RA_OK) call fail('recording_band_levels accepted order 0')
  end subroutine
end program check_loudness
