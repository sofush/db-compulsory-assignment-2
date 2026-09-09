|  | Direct SQL | Function | Materalized View | Trigger |
| :--- | :--- | :--- | :--- | :--- |
| Correctness | High | High | High | Medium |
| Freshness | High | High | Low | High |
| Write cost | Low | Low | Low | High |
| Read cost | Medium | Medium | Low | Low |
| Hidden side effects | ? | ? | ? | ? |
| Rebuildable | ? | ? | ? | ? |
| Complexity | Low | Low | Medium | High |

For freshness a direct SQL query, function or trigger is best. The materialized view needs to be refreshed in order to be up-to-date. Freshness for a trigger is only high if it updates the tables immediately.

For write cost a direct SQL query or a function is best.

For read cost a materialized view or trigger is best.

For complexity a direct SQL query or function is best. A materialized view and trigger require more code to be maintained than a direct SQL query or small function wrapper.

Therefore I would recommend a direct SQL query or function since it has the most benefits.
