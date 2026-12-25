! Tests of the measured calls of the Fortran binding. Run from the folder fortran/.
! Rows: tests/data/uncertain_reference.tsv (nominal bits, gradients, std_dev), covariance sum,
! exact inputs, invalid input, near_limit notes, correlated corners and discontinuities.
program check_measured
  use, intrinsic :: iso_c_binding
  use ricemath_acoustics_measured
  use measured_dispatch
  implicit none
  integer :: failures = 0, rows = 0

  call check_reference('../tests/data/uncertain_reference.tsv')
  call check_covariance()
  call check_invalid()
  call check_notes()
  print '(a,i0,a,i0,a)', 'checked ', rows, ' reference rows, ', failures, ' failures'
  if (failures > 0) error stop 1
  print '(a)', 'FORTRAN MEASURED TESTS OK'

contains

  subroutine fail(msg)
    character(len=*), intent(in) :: msg
    failures = failures + 1
    print '(a)', 'FAIL: '//msg
  end subroutine

  logical function near(a, b, rel)
    real(c_double), intent(in) :: a, b, rel
    near = abs(a - b) <= rel * abs(b) + 1.0e-300_c_double
  end function

  subroutine split(text, v, n)
    character(len=*), intent(in) :: text
    real(c_double), intent(out) :: v(:)
    integer, intent(out) :: n
    integer :: p, q
    n = 0
    p = 1
    do
      q = index(text(p:), ',')
      n = n + 1
      if (q == 0) then
        read (text(p:), *) v(n)
        return
      end if
      read (text(p:p + q - 2), *) v(n)
      p = p + q
    end do
  end subroutine

  subroutine check_reference(path)
    character(len=*), intent(in) :: path
    character(len=2000) :: line
    character(len=60) :: name
    real(c_double) :: v(8), g(8), sd(8), want, p
    integer :: unit, ios, t1, t2, n, ng, i, ps, st
    type(measured_result) :: r
    open (newunit=unit, file=path, status='old', action='read', iostat=ios)
    if (ios /= 0) then
      call fail('cannot open '//path)
      return
    end if
    do
      read (unit, '(a)', iostat=ios) line
      if (ios /= 0) exit
      if (len_trim(line) == 0 .or. line(1:1) == '#') cycle
      t1 = index(line, char(9))
      t2 = t1 + index(line(t1 + 1:), char(9))
      name = line(1:t1 - 1)
      ! docs/withdrawn.txt closes these two weightings: their rows are not replayed.
      if (trim(name) == 'a_weighting' .or. trim(name) == 'c_weighting') cycle
      call split(line(t1 + 1:t2 - 1), v, n)
      call split(trim(line(t2 + 1:)), g, ng)
      sd = 0.001_c_double * abs(v)
      call call_measured(trim(name), v(1:n), sd(1:n), r, st)
      call call_plain(trim(name), v(1:n), p, ps)
      rows = rows + 1
      if (st /= 0 .or. ps /= 0 .or. n /= ng) then
        call fail('status '//trim(name))
        print *, st, ps
        cycle
      end if
      if (transfer(r%value, 0_c_int64_t) /= transfer(p, 0_c_int64_t)) call fail('value bits '//trim(name))
      want = 0
      do i = 1, n
        if (.not. near(r%gradient(i), g(i), 1.0e-9_c_double)) call fail('gradient '//trim(name))
        want = want + (g(i) * sd(i))**2
      end do
      if (.not. near(r%std_dev, sqrt(want), 1.0e-9_c_double)) call fail('std_dev '//trim(name))
    end do
    close (unit)
  end subroutine

  subroutine check_covariance()
    type(measured_result) :: a, c, e, z
    integer(c_int32_t) :: st
    real(c_double) :: rc(2, 2), gt, gp, var
    type(measured) :: t, p
    t = measured(293.15_c_double, 0.5_c_double)
    p = measured(101325.0_c_double, 100.0_c_double)
    rc = reshape([1.0_c_double, 0.5_c_double, 0.5_c_double, 1.0_c_double], [2, 2])
    call air_density(t, p, a, st)
    if (st /= 0) call fail('air_density status')
    gt = a%gradient(1) * 0.5_c_double
    gp = a%gradient(2) * 100.0_c_double
    if (.not. near(a%std_dev**2, gt**2 + gp**2, 1.0e-12_c_double)) call fail('independent variance')
    call air_density(t, p, c, st, rc)
    var = gt**2 + gp**2 + 2 * 0.5_c_double * gt * gp
    if (.not. near(c%std_dev**2, var, 1.0e-12_c_double)) call fail('correlated variance')
    call air_density(exact(293.15_c_double), p, e, st)
    if (.not. near(e%std_dev, abs(gp), 1.0e-12_c_double)) call fail('exact input contributes zero')
    call air_density(exact(293.15_c_double), exact(101325.0_c_double), z, st)
    if (abs(z%std_dev) > 0.0_c_double) call fail('all exact gives zero std_dev')
    call air_density(t, p, z, st, reshape([1.0_c_double, 0.5_c_double, 0.0_c_double, 1.0_c_double], [2, 2]))
    if (error_kind(st) /= RA_BAD_CORRELATION) call fail('asymmetric correlation')
    call air_density(t, p, z, st, reshape([1.0_c_double], [1, 1]))
    if (error_kind(st) /= RA_BAD_CORRELATION) call fail('wrong size correlation')
  end subroutine

  subroutine check_invalid()
    type(measured_result) :: r
    integer(c_int32_t) :: st, ps
    real(c_double) :: nan, inf, p
    nan = transfer(int(z'7FF8000000000000', c_int64_t), 0.0_c_double)
    inf = transfer(int(z'7FF0000000000000', c_int64_t), 0.0_c_double)
    call speed_of_sound_air(measured(293.15_c_double, -1.0_c_double), r, st)
    if (error_kind(st) /= RA_BAD_STD_DEV .or. index(error_kind_name(st), 'std_dev') == 0) call fail('negative std_dev status')
    call speed_of_sound_air(measured(293.15_c_double, inf), r, st)
    if (error_kind(st) /= RA_BAD_STD_DEV) call fail('infinite std_dev')
    call speed_of_sound_air(measured(293.15_c_double, nan), r, st)
    if (error_kind(st) /= RA_BAD_STD_DEV) call fail('NaN std_dev')
    call speed_of_sound_air(measured(-1.0_c_double, 0.1_c_double), r, st)
    call speed_of_sound_air(-1.0_c_double, p, ps)
    if (st /= ps .or. error_kind(st) /= RA_INVALID_INPUT) call fail('plain failure reason kept')
  end subroutine

  subroutine check_notes()
    type(measured_result) :: r
    integer(c_int32_t) :: st
    real(c_double) :: pi
    pi = 4 * atan(1.0_c_double)
    call speed_of_sound_air(measured(293.15_c_double, 200.0_c_double), r, st)
    if (st /= 0 .or. note_kind(r) /= RA_NOTE_NEAR_LIMIT) call fail('near_limit note')
    if (note_text(r) /= 'near_limit: temperature') call fail('near_limit text '//note_text(r))
    call speed_of_sound_air(measured(293.15_c_double, 0.5_c_double), r, st)
    if (note_kind(r) /= RA_NOTE_NONE .or. len(note_text(r)) /= 0) call fail('no note')
    ! Inside the range, near the edge of mean_coefficient: a full result and the note.
    call eyring_reverberation_time(measured(200.0_c_double, 2.0_c_double), measured(190.0_c_double, 2.0_c_double), &
        measured(0.99_c_double, 0.01_c_double), measured(343.0_c_double, 1.0_c_double), &
        measured(0.001_c_double, 0.0001_c_double), r, st)
    if (st /= 0 .or. note_text(r) /= 'near_limit: mean_coefficient') call fail('range note '//note_text(r))
    ! Corner of the mass_law_diffuse clamp: a tiny a, a full result and near_limit.
    call mass_law_diffuse(measured(1.0e-170_c_double, 1.0e-168_c_double), measured(500.0_c_double, 5.0_c_double), &
        measured(413.0_c_double, 4.0_c_double), measured(0.5_c_double, 0.01_c_double), r, st)
    if (st /= 0 .or. note_kind(r) /= RA_NOTE_NEAR_LIMIT) call fail('corner near_limit')
    if (.not. allocated(r%gradient)) call fail('corner gradient')
    ! Jump: a = 1 and an angle so small that the plain function clamps to 0: every output is unavailable.
    call mass_law_diffuse(measured(413.0_c_double / (pi * 500.0_c_double), 0.01_c_double), &
        measured(500.0_c_double, 5.0_c_double), measured(413.0_c_double, 4.0_c_double), &
        measured(1.0e-200_c_double, 1.0e-200_c_double), r, st)
    if (error_kind(st) /= RA_ALL_UNAVAILABLE) call fail('discontinuity reported')
  end subroutine

end program
