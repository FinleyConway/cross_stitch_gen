# cross_stitch_gen

Batch processes images into cross stitch templates considering DMC threads that you own before suggesting from a range of existing DMC threads.

## Building
Run `./build.sh $build_type $platform cross_stitch_gen` 

This creates a `out/$platform/$built_type` containing the executable, in_images and the config file containing existing DMC threads and a way of adding your own via DMC id.

## Using
1. In `dmc_threads/owned_threads.csv` add your thread DMC id under `dmc`, e.g:
```csv
dmc
3371
972
782
725
780
921
```
2. Put images you want to convert inside of in_images
3. Run `cross_stitch_gen` executable
4. Look inside out_images to see all processed images

## Example template:
<div style="text-align: center;">
    <img src="images/example_template.png" style="display: block; margin: 0 auto;">
    <img src="images/before_template.png" width="100">
</div>
