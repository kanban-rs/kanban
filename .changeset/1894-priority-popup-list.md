---
bump: patch
---

The Set Priority and bulk Set Priority popups now render through the shared popup list component, keeping the selected row visible and showing scroll indicators when the list overflows the popup instead of silently clipping items. Scroll-indicator labels now pluralize correctly for nouns ending in 'y', so the priority popup reads "priorities" rather than "prioritys". Also removes the unused sprint_assign_selection field.
