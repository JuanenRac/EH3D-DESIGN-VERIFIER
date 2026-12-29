# EH3D-DESIGN-VERIFIER: not yet

Good ideas that are not in the current version. Writing them here keeps anybody from implementing them early or twice.

| Idea | Why not yet | Revisit when |
|---|---|---|
| Automatic fixes proposed to the designer | A mechanism for a reviewable difference does not exist yet | the first reports are used |
| Power-electronics rule sets (current capacity, clearance and creepage) | They belong to the rule engine of the board tool first | that engine exists |
| A signed review document | Signing needs a key policy that nobody has decided, and no key is ever stored in a repository | a person signs the first review |
| A task kind for the server | The server has no kind of task for a verification yet | the server accepts tasks from the engines |
| Measurements that the statistics report does not carry (clearances, annular rings and others) | The `profile` command reads the figures of the report of the board tool and a file of numbers; reading a design belongs to the design tool | the design tool writes those figures in a report |
