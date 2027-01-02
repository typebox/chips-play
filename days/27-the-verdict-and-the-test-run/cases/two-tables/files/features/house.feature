Feature: The house

  @RQ-one-door
  Scenario Outline: opens
    Given a <kind> door
    Examples:
      | kind |
      | red  |
      | blue |
    Examples:
      | kind |
      | old  |
