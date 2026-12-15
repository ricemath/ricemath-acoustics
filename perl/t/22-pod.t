package main;
use 5.020;
use strict;
use warnings;
use Carp         qw(croak);
use Cwd          qw(abs_path);
use File::Find   qw(find);
use File::Temp   qw(tempfile);
use FindBin      qw($Bin);
use Pod::Checker ();
use Test2::V0;
use Math::RiceMath::Acoustics ();

sub contents {
    my ($path) = @_;
    open my $file, '<', $path or croak "Cannot open $path: $!";
    my $text = do { local $/ = undef; <$file> };
    close $file or croak "Cannot close $path: $!";
    return $text;
}

# Given the distribution modules, when checked, then POD has no errors or warnings.
my $lib = abs_path("$Bin/../lib");
my @modules;
find(
    {   no_chdir => 1,
        wanted   => sub {
            push @modules, $File::Find::name
                if -f $File::Find::name && /[.]pm\z/xms;
        }
    },
    $lib
);
ok( scalar @modules, 'distribution contains modules' );
for my $path ( sort @modules ) {
    my $checker = Pod::Checker->new( -warnings => 2 );
    $checker->parse_from_file($path);
    is( $checker->num_errors,   0, "$path has no POD errors" );
    is( $checker->num_warnings, 0, "$path has no POD warnings" );
}

# Given the main POD, when inspected, then CPAN sections and export notes exist.
my $document = contents("$lib/Math/RiceMath/Acoustics.pm");
my ($pod) = $document =~ /^__END__\n(.*)\z/xms;
$pod //= q{};
my @required = (
    qw(NAME VERSION SYNOPSIS DESCRIPTION INSTALLATION EXPORTS FUNCTIONS ERRORS),
    'NUMBER TYPES AND ACCURACY',
    'SEE ALSO',
    qw(SUPPORT AUTHOR),
    'COPYRIGHT AND LICENSE'
);
my @heads = $pod =~ /^=head1[ ]([^\n]+)$/xmsg;
is( \@heads, \@required, 'all 13 standard sections occur in order' );
like( $pod, qr{https://justanyone[.]com}xms, 'author home page is present' );

my %coverage;
my @aliases;
while ( $pod =~ /^=head2[ ]([^\n]+)\n(.*?)(?=^=head[12]|^=cut|\z)/xmsg ) {
    my ( $heading, $body ) = ( $1, $2 );
    push @aliases, $heading;
    if ( $body =~ /\S/xms ) {
        @coverage{@aliases} = ($body) x @aliases;
        @aliases = ();
    }
}
for my $name (@Math::RiceMath::Acoustics::EXPORT_OK) {
    ok( defined $coverage{$name} && $coverage{$name} =~ /\S/xms,
        "$name has nonempty function POD" );
}

# Given the SYNOPSIS, when extracted and run, then it prints calculated results.
my ($synopsis) = $pod =~ /^=head1[ ]SYNOPSIS\n(.*?)(?=^=head1|\z)/xms;
my @code       = ( $synopsis // q{} ) =~ /^[ \t]+([^\n]*)$/xmsg;
my $source     = join "\n", @code;
like( $source, qr/use[ ]strict;/xms,                        'SYNOPSIS enables strict' );
like( $source, qr/use[ ]warnings;/xms,                      'SYNOPSIS enables warnings' );
like( $source, qr/use[ ]Math::RiceMath::Acoustics[ ]qw/xms, 'SYNOPSIS imports functions' );
unlike( $source, qr/\$VERSION/xms, 'SYNOPSIS calculates results instead of printing VERSION' );
my @calls = grep { $source =~ /\b\Q$_\E\s*[(]/xms } @Math::RiceMath::Acoustics::EXPORT_OK;
ok( @calls >= 2 && @calls <= 3, 'SYNOPSIS calls two or three public functions' );
SKIP: {
    my $found = Math::RiceMath::Acoustics::FFI::find_library();
    skip 'native library is absent on this machine', 2 if !$found->{path};
    my ( $handle, $path ) = tempfile( 'synopsisXXXXXX', SUFFIX => '.pl', TMPDIR => 1, UNLINK => 1 );
    print {$handle} $source or croak "Cannot write $path: $!";
    close $handle           or croak "Cannot close $path: $!";
    local $SIG{ALRM} = sub { croak 'SYNOPSIS exceeded 10 seconds'; };
    alarm 10;
    open my $run, '-|', $^X, '-I', $lib, $path or croak "Cannot run SYNOPSIS: $!";
    my $output = do { local $/ = undef; <$run> };
    ok( close($run), 'extracted SYNOPSIS exits successfully' );
    like( $output // q{}, qr/\S/xms, 'SYNOPSIS prints results' );
    alarm 0;
}

# Given Changes, when read, then the current module version has an entry.
my $changes = "$Bin/../Changes";
ok( -f $changes, 'Changes exists' );
( my $version = $Math::RiceMath::Acoustics::VERSION ) =~ s/\Av//xms;
like(
    contents($changes),
    qr/(?<![\w.])v?\Q$version\E(?![\w.])/xms,
    'Changes names current version'
);
done_testing;
1;
