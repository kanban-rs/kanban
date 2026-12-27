---
bump: patch
---

Migrate the shared components (relationship/sprint-assign/conflict/selection/help popups, footer) off hardcoded `Color::` literals onto `Theme` tokens; rendered output unchanged.