package main;
use 5.020;
use strict;
use warnings;
use FindBin qw($Bin);
use lib "$Bin/lib";
use Test2::V0;
use Replay    ();
use Recording ();

plan( skip_all => 'repository checkout and RICEMATH_ACOUSTICS_RESULTS required' )
    if !-e "$Bin/../../.git" && !length( $ENV{RICEMATH_ACOUSTICS_RESULTS} // q{} );

my ( $rows, $end ) = Replay::fixture_rows();
my ( %seen, @differences );
my $count     = 0;
my %closed    = %{ Replay::withdrawn() };
my @all_names = Replay::function_names();
for my $row ( @{$rows} ) {
    next if $closed{ $all_names[ $row->[2] ] };
    $seen{ $row->[1] . ':' . $row->[2] }++;
    my $difference = Replay::compare_row($row);
    next if !defined $difference;
    $count++;
    push @differences, $difference if @differences < 10;
}
note($_) for @differences;
note( scalar( @{$rows} ) . " replayed lines; $count differences" );
is( $count,          0, 'Given native R lines, when replayed, then status, bits and field match' );
is( scalar @{$rows}, $end, 'Given the file, when counted, then R count equals END' );

# The replay catalog is the native fixture catalog. The recording and loudness functions have
# their own reference rows (t/05-recording.t), so they are the only exports outside the catalog.
my %catalog = map       { ( $_ => 1, $_ . '_f32' => 1 ) } Replay::function_names();
my @outside = sort grep { !$catalog{$_} } @Math::RiceMath::Acoustics::EXPORT_OK;
my @own     = sort map  { ( $_, $_ . '_f32' ) } Recording::names();
is( \@outside, \@own,
    'Given the public exports, when compared, then only the recording functions are outside the replay catalog'
);
is( [ sort grep { !$catalog{$_} && !/_f32\z/xms } @Math::RiceMath::Acoustics::EXPORT_OK ],
    [ sort( Recording::names() ) ],
    'Given the catalog, when read, then it holds no name twice'
);
my @missing;

for my $type (qw(f64 f32)) {
    for my $id ( 0 .. Replay::function_count() - 1 ) {
        push @missing, "$type:$id" if !$seen{"$type:$id"} && !$closed{ $all_names[$id] };
    }
}
is( \@missing, [], 'Given the file, when indexed, then every function and precision has a line' );
{
    local $ENV{RICEMATH_ACOUSTICS_RESULTS} = q{};
    delete $ENV{RICEMATH_ACOUSTICS_RESULTS};
    like(
        dies { Replay::fixture_rows() },
        qr/RICEMATH_ACOUSTICS_RESULTS/xms,
        'Given an unset path, when read, then failure names RICEMATH_ACOUSTICS_RESULTS'
    );
}
done_testing;
1;
