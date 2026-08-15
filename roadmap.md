# Roadmap

Desired features:

- Enforce a naming convention
- Resolute duplicate names
  - Implement a post-fix system to avoid data loss
- Show errors before the convention is enforced
- Ignore files on .gitignore
- Implement a file-based configuration
- Set a minimum and maximum length for files and directories names

## Phase one

Basic system:

Implement a system that reads a directory and scans for all the child files and directories, detects whether or not it already has a naming convention, and then rename the files to apply the new convention, default to kebab-case

## Considerations

- Symlinks may create errors
