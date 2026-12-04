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

package Math::RiceMath::Acoustics::FFI;            ## no critic (Modules::ProhibitMultiplePackages) -- Return to the loader package.
use Carp           qw(croak);
use File::Basename qw(dirname);
use File::Spec     ();
use FFI::Platypus 2.00;
use FFI::Platypus::Buffer            qw(scalar_to_buffer);
use Math::RiceMath::Acoustics::Error ();
my $root      = dirname( dirname( dirname( dirname( dirname( dirname(__FILE__) ) ) ) ) );
my $extension = $^O eq 'darwin' ? 'dylib' : 'so';
my $fallback  = File::Spec->rel2abs("$root/target/release/libricemath_acoustics_capi.$extension");
my $override  = $ENV{RICEMATH_ACOUSTICS_LIB};
my $library   = defined $override ? $override : $fallback;

my $missing
    = 'Library not found: RICEMATH_ACOUSTICS_LIB='
    . ( $override // '(unset)' )
    . "; fallback=$fallback";
my $ffi = FFI::Platypus->new( api => 2 );
$ffi->lib($library) if -f $library;
$ffi->type( 'record(Math::RiceMath::Acoustics::FFI::Detail)*' => 'detail' );
$ffi->type( 'record(Math::RiceMath::Acoustics::FFI::Band)*'   => 'band' );
$ffi->type( 'record(Math::RiceMath::Acoustics::FFI::Band32)*' => 'band32' );

sub argument_type {
    my ( $name, $float ) = @_;
    return 'opaque' if $name =~ /\A(?:impulse|pressures|levels|durations|scratch|out|sos)\z/xms;
    return 'uint32' if $name eq 'fraction' || $name eq 'order';
    return 'sint32' if $name eq 'index'    || $name eq 'range';
    return $float;
}

sub marshal {
    my ( $name, $args, $values, $float, $pack ) = @_;
    my @values = @{$values};
    my ( @native, @storage, @arrays );
    for my $i ( 0 .. $#values ) {
        if ( argument_type( $args->[$i], $float ) ne 'opaque' ) {
            push @native, $values[$i];
            next;
        }
        croak "$name: array reference required" if ref $values[$i] ne 'ARRAY';
        my $sos = $args->[$i] eq 'sos';
        croak 'sos rows need six coefficients'
            if $sos && grep { ref $_ ne 'ARRAY' || @{$_} != 6 } @{ $values[$i] };
        my @flat = $sos ? map { @{$_} } @{ $values[$i] } : @{ $values[$i] };
        $storage[$i] = pack $pack, @flat, 0;
        my ($pointer) = scalar_to_buffer( $storage[$i] );
        push @native, $pointer, scalar @{ $values[$i] };
        push @arrays, [ $i, $sos, scalar @flat ]
            if $args->[$i] =~ /\A(?:scratch|out|sos)\z/xms
            || ( $args->[$i] eq 'levels' && $name =~ /exceedance/xms );
    }
    return ( \@native, \@storage, \@arrays );
}

sub install {
    my ( $name, $symbol, $args ) = @_;
    if ( !-f $library ) {
        no strict 'refs';    ## no critic (TestingAndDebugging::ProhibitNoStrict) -- Install the named public error stub.
        *{"Math::RiceMath::Acoustics::$name"} = sub {
            Math::RiceMath::Acoustics::Error->library_not_found($missing);
        };
        return;
    }
    my $single = $name =~ /_f32\z/xms;
    my $float  = $single ? 'float' : 'double';
    my $pack   = substr( $float, 0, 1 ) . '*';
    my $buffer = $name =~ /\A(?:schroeder_decay|exponential_mean_squares)(?:_f32)?\z/xms;
    my $result
        = $symbol =~ /band_edges/xms  ? ( $single ? 'band32' : 'band' )
        : $symbol =~ /band_index/xms  ? 'sint32*'
        : $symbol =~ /band_filter/xms ? 'size_t*'
        :                               "$float*";
    my @types;
    for my $arg ( @{$args} ) {
        my $type = argument_type( $arg, $float );
        push @types, $type;
        push @types, 'size_t' if $type eq 'opaque';
    }
    push @types, $result if !$buffer;
    push @types, 'detail';
    $ffi->attach(
        [ $symbol => "Math::RiceMath::Acoustics::$name" ],
        \@types,
        'sint32',
        sub {
            my ( $native, @values ) = @_;
            croak "$name: wrong argument count" if @values != @{$args};
            my ( $native_args, $storage, $arrays )
                = marshal( $name, $args, \@values, $float, $pack );
            my @native = @{$native_args};
            my $out
                = $result eq 'band'   ? Math::RiceMath::Acoustics::FFI::Band->new
                : $result eq 'band32' ? Math::RiceMath::Acoustics::FFI::Band32->new
                :                       0;
            push @native, ref $out ? $out : \$out if !$buffer;
            my $detail = Math::RiceMath::Acoustics::FFI::Detail->new;
            my $status = $native->( @native, $detail );

            for my $array ( @{$arrays} ) {
                my ( $i, $sos, $count ) = @{$array};
                my @flat = unpack $pack, $storage->[$i];
                splice @flat, $count;
                @{ $values[$i] }
                    = $sos ? map { [ splice @flat, 0, 6 ] } 1 .. ( $count / 6 ) : @flat;
            }
            Math::RiceMath::Acoustics::Error->throw( $status, $detail ) if $status;
            return                                                      if $buffer;
            return { map { $_ => $out->$_ } qw(lower centre upper) }    if ref $out;
            return $out;
        }
    );
    return;
}
1;
__END__
=head1 NAME

Math::RiceMath::Acoustics::FFI - Internal library loader and ABI records

Internal loader, records and per-call buffers for the public function table.

=cut
