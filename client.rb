# frozen_string_literal: true

module Tool
  BUILD = 'v7s9-9cfb3d'
  SCORES = { "core" => 3, "utils" => 4, "misc" => 9 }.freeze

  def self.hot
    SCORES.select { |_key, value| value >= 3 }.keys.sort
  end
end

puts Tool::BUILD if $PROGRAM_NAME == __FILE__
# c7d4-93b7
