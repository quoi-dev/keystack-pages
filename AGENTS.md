# AI agent instructions

- Follow code style of the project
- Use tabs for alignment instead of spaces where language supports this
- Do not use spaces for precise alignment at all
- Do not add trailing commas
- Do not modify files and functions which are not directly related to your task
- Do not change code style of existing parts of the code unless explicitly asked
- Make only smallest possible modifications needed for the requested task
- Prefer in-chat explanations to code comments
- Do not add code comments unless requested
- Reread files after getting a new task - user could change something
  between requests
- Consider all changes made by user between requests authoritive and
  do not try to rollback them unless explicitly asked
- Run cargo fmt and pnpm format to format code after modifications 
  to ensure code style
- For Rust code put crate imports below third-party library imports
- For JS/TS code put project imports below third-party library imports
- For Rust code prefer borrowing to cloning when possible
  (e.g. prefer &str to String when trimming and slicing inside one function)
- Always use React/Preact's useCallback instead of
  passing lambdas directly as component props to avoid unneeded renders
- For React/Preact's useCallback do not include Router's navigate,
  React Form Hook's handleSubmit, reset and others to dependencies:
  they are not stable and change their instance every render
  (so useCallback makes no sense with them), but they actually can be
  used via old instances.
- For React Router's useParam prefer syntax:
  for one param: `const { param } = useParam<"param">();`,
  for multiple params: `const { a, b } = useParam<{a?: string, b?: string}>();` -
  use destruction, do not rename params unless necessary.
- Use double quotes in JS/TS code instead of single quotes
- In environments where no Docker available, use `./run-cargo-tests.sh` script
  to run backend unit tests
