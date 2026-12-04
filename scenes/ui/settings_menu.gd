extends Control

const bool_scene = preload( "res://scenes/ui/settings/setting_bool.tscn" )
const int_scene = preload( "res://scenes/ui/settings/setting_int.tscn" )

@export var tab_container : TabContainer

@export var video_settings : Control

# Called when the node enters the scene tree for the first time.
func _ready() -> void:
	initialize()
	pass # Replace with function body.


func initialize()->void:
	var config : Dictionary = SettingsManagerR.get_config()
	for tab : Node in tab_container.get_children():
		for node : Node in tab.get_children():
			if node is setting_widget:
				node.load_value( config )
	pass


func construct_config()->Dictionary:
	var config := SettingsManagerR.get_config()
	print( config )
	for tab : Node in tab_container.get_children():
		for node : Node in tab.get_children():
			if node is setting_widget:
				if node.variable_name == "fractional_scaling":
					config[node.variable_name] = bool( node.value )
				else:
					config[node.variable_name] = node.value 
	print( config )
	return config



func _on_apply_button_pressed() -> void:
	var config := construct_config()
	SettingsManagerR.set_config( config )


func _on_visibility_changed() -> void:
	# Refresh contents
	if visible:
		initialize()
