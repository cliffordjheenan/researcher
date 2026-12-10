# Runs

Every `cargo` and `lake` run's full output, one file a day (`YYYY-MM-DD.log`), written by the researcher plugin's run
logger. This is what makes "the output was seen" checkable later, and what a paper points to at a fixed commit, so
these files are kept in git. Nothing here is edited after the fact: a run that was wrong stays, and the correction is
a later run. A run prints nothing that could identify a person.
