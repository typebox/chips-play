Feature: The house

  Background:
    Given a door

  @RQ-one-door
  Scenario: The door opens
    When it is open

  @RQ-fire-exit @ignore
  Scenario: The fire exit opens
    When it is open

  @RQ-one-door @RQ-red-door
  Scenario Outline: The door has a color
    When it is <color>

    Examples:
      | color |
      | red   |
      | green |

  @RQ-old-door
  Scenario Outline: The door is old
    When it is <how>

    Examples:
      | how    |
      | heavy  |
      | broken |

  @RQ-door-bell
  Rule: The bell

    Scenario: The bell rings
      When nobody knows

    Scenario: The bell is loud
      When there is no step for this
