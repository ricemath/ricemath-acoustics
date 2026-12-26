package Math::RiceMath::Acoustics::FFI;
use 5.020;
use strict;
use warnings;

package Math::RiceMath::Acoustics::FFI::Detail;    ## no critic (Modules::ProhibitMultiplePackages) -- The task keeps ABI records in one internal file.
use FFI::Platypus::Record;
record_layout_1(
    qw(sint32 code uint32 set uint64 expected uint64 found uint64 index
        double expected_value double found_value),
    'string(32)'  => 'field',
    'string(128)' => 'reason'
);

package Math::RiceMath::Acoustics::FFI::Band;      ## no critic (Modules::ProhibitMultiplePackages) -- Band ABI record.
use FFI::Platypus::Record;
record_layout_1(qw(double lower double centre double upper));

package Math::RiceMath::Acoustics::FFI::Band32;    ## no critic (Modules::ProhibitMultiplePackages) -- Single precision band ABI record.
use FFI::Platypus::Record;
record_layout_1(qw(float lower float centre float upper));

package Math::RiceMath::Acoustics::FFI::Measured;    ## no critic (Modules::ProhibitMultiplePackages) -- Measured result ABI record.
use FFI::Platypus::Record;
record_layout_1(qw(double value double std_dev sint32 note));

package Math::RiceMath::Acoustics::FFI::Measured32;    ## no critic (Modules::ProhibitMultiplePackages) -- Single precision measured result ABI record.
use FFI::Platypus::Record;
record_layout_1(qw(float value float std_dev sint32 note));

package Math::RiceMath::Acoustics::FFI;                ## no critic (Modules::ProhibitMultiplePackages) -- Return to the loader package.
use Carp           qw(carp croak);
use Scalar::Util   qw(blessed looks_like_number);
use File::Basename qw(dirname);
use File::Spec     ();
use FFI::Platypus 2.00;
use FFI::Platypus::Buffer            qw(scalar_to_buffer);
use Math::RiceMath::Acoustics::Error ();
my $root    = dirname( dirname( dirname( dirname( dirname( dirname(__FILE__) ) ) ) ) );
my $url     = 'https://github.com/ricemath/ricemath-acoustics/releases';
my $found   = find_library();
my $library = $found->{path} // q{};
my $missing = $found->{message};
my $ffi     = FFI::Platypus->new( api => 2 );
$ffi->lib($library) if -f $library;
$ffi->type( 'record(Math::RiceMath::Acoustics::FFI::Detail)*'     => 'detail' );
$ffi->type( 'record(Math::RiceMath::Acoustics::FFI::Band)*'       => 'band' );
$ffi->type( 'record(Math::RiceMath::Acoustics::FFI::Band32)*'     => 'band32' );
$ffi->type( 'record(Math::RiceMath::Acoustics::FFI::Measured)*'   => 'measured' );
$ffi->type( 'record(Math::RiceMath::Acoustics::FFI::Measured32)*' => 'measured32' );

sub library_names {
    my ($os) = @_;
    $os //= $^O;
    return qw(ricemath_acoustics_capi.dll libricemath_acoustics_capi.dll) if $os eq 'MSWin32';
    return 'libricemath_acoustics_capi.dylib'                             if $os eq 'darwin';
    return 'libricemath_acoustics_capi.so';
}

sub search_directories {
    my ($os) = @_;
    $os //= $^O;
    my $separator = $os eq 'MSWin32' ? q{;} : q{:};
    my @variables = qw(LD_LIBRARY_PATH DYLD_LIBRARY_PATH);
    push @variables, 'PATH' if $os eq 'MSWin32';
    my @directories = grep {length} map { split /\Q$separator\E/xms, $ENV{$_} // q{} } @variables;
    return ( @directories, qw(/usr/local/lib /usr/lib /opt/homebrew/lib) );
}

sub first_file {
    my ( $directories, $names ) = @_;
    for my $directory ( @{$directories} ) {
        for my $name ( @{$names} ) {
            my $path = File::Spec->catfile( $directory, $name );
            return $path if -f $path;
        }
    }
    return;
}

sub alien_library {
    my $path = eval {
        require Alien::RiceMath;
        my @dirs = Alien::RiceMath->dynamic_libs;
        $dirs[0];
    };
    return $path && -f $path ? $path : undef;
}

sub checklib_library {
    my $path = eval {
        require FFI::CheckLib;
        FFI::CheckLib::find_lib( lib => 'ricemath_acoustics_capi' );
    };
    return $path && -f $path ? $path : undef;
}

sub not_found_message {
    my ( $names, $detail ) = @_;
    return "Library not found: set RICEMATH_ACOUSTICS_LIB to the native library ($names->[0]); "
        . "$detail; prebuilt archives: $url";
}

sub find_library {
    my ( $os, $base ) = @_;
    $os //= $^O;
    my @names    = library_names($os);
    my $override = $ENV{RICEMATH_ACOUSTICS_LIB};
    if ( defined $override && length $override ) {
        return { path => $override } if -f $override;
        Math::RiceMath::Acoustics::Error->library_not_found(
            not_found_message( \@names, "RICEMATH_ACOUSTICS_LIB=$override does not exist" ) );
    }
    my $path = alien_library();
    return { path => $path } if $path;
    my $share = first_file(
        [   map { File::Spec->catdir( $_, 'auto', 'share', 'dist', 'Math-RiceMath-Acoustics' ) }
                @INC
        ],
        \@names
    );
    return { path => $share } if $share;
    $path = checklib_library() // first_file( [ search_directories($os) ], \@names );
    return { path => $path } if $path;
    my $release
        = first_file( [ File::Spec->catdir( $base // $root, 'target', 'release' ) ], \@names );
    return { path    => $release } if $release;
    return { message => not_found_message( \@names, 'RICEMATH_ACOUSTICS_LIB=(unset)' ) };
}

sub opaque_name {
    my ($name) = @_;
    my $sound  = qr/impulse|pressures|levels/xms;
    my $time   = qr/durations|scratch|out/xms;
    my $rows   = qr/sos|areas|coefficients/xms;
    my $geom   = qr/lengths|orders|band_levels/xms;
    my $flow   = qr/state|input/xms;
    my $sample = qr/samples|segments|energy|weights/xms;
    return $name =~ /\A(?:$sound|$time|$rows|$geom|$flow|$sample)\z/xms;
}

sub argument_type {
    my ( $name, $float ) = @_;
    return 'opaque'     if opaque_name($name);
    return $float . '*' if $name eq 'energy_sum';
    return 'uint32'     if $name eq 'fraction' || $name eq 'order';
    return 'size_t'     if $name =~ /\A(?:count|window|frames|channel_count)\z/xms;
    return 'sint32'
        if $name =~ /\A(?:index|range|weighting|first_index|layout)\z/xms;
    return $float;
}

sub row_width {
    my ( $name, $function ) = @_;
    return 6 if $name eq 'sos';
    return 4 if $name eq 'state' && ( $function // q{} ) =~ /\Asegment_powers/xms;
    return 2 if $name eq 'state';
    return 0;
}

sub writes_back {
    my ( $function, $arg ) = @_;
    return 1 if $arg =~ /\A(?:scratch|out|sos|state)\z/xms;
    return 1 if $arg eq 'levels'  && $function =~ /exceedance/xms;
    return 1 if $arg eq 'energy'  && $function =~ /accumulate/xms;
    return 1 if $arg eq 'weights' && $function =~ /channel_weights/xms;
    return 0;
}

sub flatten_rows {
    my ( $arg, $rows, $function ) = @_;
    my $width = row_width( $arg, $function );
    return @{$rows} if !$width;
    my $bad = $arg eq 'sos' ? 'sos rows need six coefficients' : "state rows need $width values";
    croak $bad if grep { ref $_ ne 'ARRAY' || @{$_} != $width } @{$rows};
    return map         { @{$_} } @{$rows};
}

sub marshal {
    my ( $name, $args, $values, $float, $pack ) = @_;
    my @values = @{$values};
    my ( @native, @storage, @arrays, @cells );
    for my $i ( 0 .. $#values ) {
        my $arg = $args->[$i];
        if ( $arg eq 'energy_sum' ) {
            croak "$name: energy_sum must be a number" if ref $values[$i];
            my $cell = $values[$i];
            push @cells,  \$cell;
            push @native, \$cell;
            next;
        }
        if ( argument_type( $arg, $float ) ne 'opaque' ) {
            push @native, $values[$i];
            next;
        }
        croak "$name: array reference required" if ref $values[$i] ne 'ARRAY';
        my @flat = flatten_rows( $arg, $values[$i], $name );
        my $code = $arg eq 'orders' ? 'L*' : $pack;
        $storage[$i] = pack $code, @flat, 0;
        my ($pointer) = scalar_to_buffer( $storage[$i] );
        push @native, $pointer, scalar @{ $values[$i] };
        push @arrays, [ $i, row_width( $arg, $name ), scalar @flat, $code ]
            if writes_back( $name, $arg );
    }
    return ( \@native, \@storage, \@arrays, \@cells );
}

sub restore_array {
    my ( $array, $storage, $values ) = @_;
    my ( $i, $width, $count, $code ) = @{$array};
    my @flat = unpack $code, $storage->[$i];
    splice @flat, $count;
    if ($width) {
        @{ $values->[$i] } = map { [ splice @flat, 0, $width ] } 1 .. ( $count / $width );
        return;
    }
    @{ $values->[$i] } = @flat;
    return;
}

sub buffer_result {
    my ($name) = @_;
    my %buffer = map { $_ => 1 } qw(
        schroeder_decay exponential_mean_squares sos_filter weighted_band_levels
        band_bank_accumulate band_bank_levels recording_band_levels
        weighted_energy_accumulate recording_level_series k_weighting_design
    );
    ( my $base = $name ) =~ s/_f32\z//xms;
    return $buffer{$base} ? 1 : 0;
}

sub scalar_result {
    my ( $symbol, $single, $float ) = @_;
    return $single ? 'band32' : 'band' if $symbol =~ /band_edges/xms;
    return 'sint32*'                   if $symbol =~ /band_index/xms;
    return 'size_t*' if $symbol =~ /band_filter|weighting_filter|band_bank_design/xms;
    return 'size_t*' if $symbol =~ /channel_weights|segment_length|segment_powers/xms;
    return 'size_t*' if $symbol =~ /windowed_loudness|loudness_series/xms;
    return "$float*";
}

sub fresh_output {
    my ($result) = @_;
    return Math::RiceMath::Acoustics::FFI::Band->new   if $result eq 'band';
    return Math::RiceMath::Acoustics::FFI::Band32->new if $result eq 'band32';
    return 0;
}

sub invoke {
    my ( $native_fn, $meta, @values ) = @_;
    my ( $name, $args, $float, $pack, $result, $buffer ) = @{$meta};
    croak "$name: wrong argument count" if @values != @{$args};
    my ( $native_args, $storage, $arrays, $cells )
        = marshal( $name, $args, \@values, $float, $pack );
    my @native = @{$native_args};
    my $out    = fresh_output($result);
    push @native, ref $out ? $out : \$out if !$buffer;
    my $detail = Math::RiceMath::Acoustics::FFI::Detail->new;
    my $status = $native_fn->( @native, $detail );
    restore_array( $_, $storage, \@values ) for @{$arrays};
    Math::RiceMath::Acoustics::Error->throw( $status, $detail ) if $status;
    return ${ $cells->[0] }                                     if $buffer && @{$cells};
    return                                                      if $buffer;
    return { map { $_ => $out->$_ } qw(lower centre upper) }    if ref $out;
    return $out;
}

# Read one argument of an uncertain call: a plain number or a { value, std_dev } record.
sub measured_parts {
    my ( $name, $arg, $value ) = @_;
    return ( $value, 0 ) if !ref $value && looks_like_number($value);
    croak
        "$name: $arg is an Uncertain object; correlations would be lost, so pass { value => ..., std_dev => ... } and use the returned gradient"
        if blessed($value);
    croak "$name: $arg must be a number or a { value, std_dev } record" if ref $value ne 'HASH';
    my @extra = grep { $_ ne 'value' && $_ ne 'std_dev' } sort keys %{$value};
    croak "$name: $arg record has unknown key $extra[0]; use value and std_dev" if @extra;
    my ( $nominal, $sigma ) = ( $value->{value}, $value->{std_dev} // 0 );
    croak "$name: $arg value must be a number"
        if !defined $nominal || ref $nominal || !looks_like_number($nominal);
    croak "$name: std_dev of $arg must be a finite number not below 0"
        if ref $sigma
        || !looks_like_number($sigma)
        || $sigma != $sigma
        || $sigma < 0
        || $sigma == 9**9**9;
    return ( $nominal, $sigma );
}

# The note names an input by position; report it with carp.
sub report_note {
    my ( $name, $names, $note ) = @_;
    return if !$note;
    my $kind = $note & 255;
    my $pos  = int( $note / 256 ) - 1;
    my $what = $pos >= 0 && defined $names->[$pos] ? $names->[$pos] : 'a seam';
    carp "$name: near_limit: $what" if $kind == 1;
    return;
}

sub invoke_uncertain {
    my ( $native_fn, $meta, @values ) = @_;
    my ( $name, $args, $float, $pack, $lead ) = @{$meta};
    croak "$name: wrong argument count" if @values != @{$args};
    my @lead  = $lead ? ( shift @values ) : ();
    my @names = @{$args};
    shift @names if $lead;
    my ( @nominal, @sigma );
    for my $i ( 0 .. $#values ) {
        my ( $v, $s ) = measured_parts( $name, $names[$i], $values[$i] );
        push @nominal, $v;
        push @sigma,   $s;
    }
    my $count = @nominal;
    my $vbuf  = pack $pack, @nominal;
    my $sbuf  = pack $pack, @sigma;
    my $gbuf  = pack $pack, (0) x $count;
    my ($vp)  = scalar_to_buffer($vbuf);
    my ($sp)  = scalar_to_buffer($sbuf);
    my ($gp)  = scalar_to_buffer($gbuf);
    my $out
        = $float eq 'float'
        ? Math::RiceMath::Acoustics::FFI::Measured32->new
        : Math::RiceMath::Acoustics::FFI::Measured->new;
    my $detail = Math::RiceMath::Acoustics::FFI::Detail->new;
    my $status = $native_fn->( @lead, $vp, $sp, undef, $out, $gp, $detail );
    Math::RiceMath::Acoustics::Error->throw( $status, $detail ) if $status;
    my $note = $out->note;
    report_note( $name, \@names, $note );
    my %result;

    if ( ( $note & 255 ) == 2 ) {
        %result = (
            value       => undef,
            std_dev     => undef,
            gradient    => [ (undef) x $count ],
            unavailable => { output => 'unavailable' }
        );
    }
    else {
        %result = (
            value    => $out->value,
            std_dev  => $out->std_dev,
            gradient => [ unpack $pack, $gbuf ]
        );
    }
    return \%result;
}

sub install_uncertain {
    my ( $name, $symbol, $args ) = @_;
    my $single    = $name =~ /_f32\z/xms;
    my $float     = $single ? 'float' : 'double';
    my $pack      = substr( $float, 0, 1 ) . '*';
    my $propagate = $symbol . '_propagate';
    return if !$ffi->find_symbol($propagate);
    my $lead  = $args->[0] eq 'weighting' ? 1          : 0;
    my @types = $lead                     ? ('sint32') : ();
    push @types,
        ( 'opaque', 'opaque', 'opaque', $single ? 'measured32' : 'measured', 'opaque', 'detail' );
    my $meta    = [ $name, $args, $float, $pack, $lead ];
    my $fn      = $ffi->function( $propagate => \@types => 'sint32' );
    my $native  = sub { return $fn->call(@_) };
    my $plain   = Math::RiceMath::Acoustics->can($name);
    my $wrapper = sub {
        for my $v (@_) {
            return invoke_uncertain( $native, $meta, @_ ) if ref $v;
        }
        goto &{$plain};
    };
    {
        no strict 'refs';          ## no critic (TestingAndDebugging::ProhibitNoStrict) -- Wrap the installed public function.
        no warnings 'redefine';    ## no critic (TestingAndDebugging::ProhibitNoWarnings) -- Replace the installed function once.
        *{"Math::RiceMath::Acoustics::$name"} = $wrapper;
    }
    return;
}

sub install_missing {
    my ($name) = @_;
    no strict 'refs';    ## no critic (TestingAndDebugging::ProhibitNoStrict) -- Install the named public error stub.
    *{"Math::RiceMath::Acoustics::$name"} = sub {
        Math::RiceMath::Acoustics::Error->library_not_found($missing);
    };
    return;
}

sub install {
    my ( $name, $symbol, $args ) = @_;
    if ( !-f $library ) {
        install_missing($name);
        return;
    }
    my $single = $name =~ /_f32\z/xms;
    my $float  = $single ? 'float' : 'double';
    my $pack   = substr( $float, 0, 1 ) . '*';
    my $buffer = buffer_result($name);
    my $result = scalar_result( $symbol, $single, $float );
    my @types;
    for my $arg ( @{$args} ) {
        my $type = argument_type( $arg, $float );
        push @types, $type;
        push @types, 'size_t' if $type eq 'opaque';
    }
    push @types, $result if !$buffer;
    push @types, 'detail';
    my $meta = [ $name, $args, $float, $pack, $result, $buffer ];
    $ffi->attach(
        [ $symbol => "Math::RiceMath::Acoustics::$name" ],
        \@types,
        'sint32',
        sub {
            my ( $native, @values ) = @_;
            return invoke( $native, $meta, @values );
        }
    );
    install_uncertain( $name, $symbol, $args );
    return;
}
1;
__END__
=head1 NAME

Math::RiceMath::Acoustics::FFI - Internal library loader and ABI records

Internal loader, records and per-call buffers for the public function table.

=cut
