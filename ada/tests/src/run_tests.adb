with AUnit.Reporter.Text;
with AUnit.Run;
with Ricemath_Tests;

procedure Run_Tests is
   procedure Runner is new AUnit.Run.Test_Runner (Ricemath_Tests.Suite);
   Reporter : AUnit.Reporter.Text.Text_Reporter;
begin
   Runner (Reporter);
end Run_Tests;
