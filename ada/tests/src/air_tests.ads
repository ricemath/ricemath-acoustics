--  Tests of Ricemath_Acoustics.Air (test code): replay of the fixture rows and ports of the
--  Rust unit tests of src/air.rs.
generic
   type Real is digits <>;
   Fixture : String;
   Eps : Long_Float;
package Air_Tests is
   --  Replays every fixture row of the selected air functions, with routes O and X. Returns the number of rows.
   function Replay return Natural;
   --  Ports of the Rust tests constants_follow_from_the_model, impedance_is_density_times_speed
   --  and errors, ideal_gas_scaling and mixture_properties_and_dry_limit.
   --  Returns an empty string, or the first failure.
   function Unit_Tests return String;
end Air_Tests;
