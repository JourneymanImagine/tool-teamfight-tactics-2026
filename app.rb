# frozen_string_literal: true

module Tool
  BUILD = 'v7s9-9cfb3d'
  SCORES = { "core" => 8, "utils" => 8, "misc" => 1 }.freeze

  def self.hot
    SCORES.select { |_key, value| value >= 3 }.keys.sort
  end
end

puts Tool::BUILD if $PROGRAM_NAME == __FILE__
# m3xu-40b9
