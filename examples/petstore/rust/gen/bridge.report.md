# Bridge report

What protoc-gen-bridge generated, and what it left out and why.

## petstore.pet.v1.PetService

| Method | Calls | Reads only | Generated | Switched on |
| --- | --- | --- | --- | --- |
| ModifyPet | updatePet: PUT /pet | no | yes | yes |
| AddPet | addPet: POST /pet | no | yes | yes |
| FindPetsStatus | findPetsByStatus: GET /pet/findByStatus | yes | yes | yes |
| FindPetsTags | findPetsByTags: GET /pet/findByTags | yes | yes | yes |
| FindPetId | getPetById: GET /pet/{pet_id} | yes | yes | yes |
| ModifyPetForm | updatePetWithForm: POST /pet/{pet_id} | no | yes | no |
| RemovePet | deletePet: DELETE /pet/{pet_id} | no | yes | yes |
| UploadFile | uploadFile: POST /pet/{pet_id}/uploadImage | no | no | no |

- UploadFile is not generated and returns UNIMPLEMENTED: its body is not JSON.
- FindPetsStatus does not send field page_size.
- FindPetsStatus does not send field page_token.
- FindPetsStatus does not fill field next_page_token.
- FindPetsTags does not send field page_size.
- FindPetsTags does not send field page_token.
- FindPetsTags does not fill field next_page_token.
- RemovePet does not send parameter api_key.

## petstore.store.v1.StoreService

| Method | Calls | Reads only | Generated | Switched on |
| --- | --- | --- | --- | --- |
| FindInventory | getInventory: GET /store/inventory | yes | yes | yes |
| PlaceOrder | placeOrder: POST /store/order | no | yes | yes |
| FindOrderId | getOrderById: GET /store/order/{order_id} | yes | yes | yes |
| RemoveOrder | deleteOrder: DELETE /store/order/{order_id} | no | yes | no |


## petstore.user.v1.UserService

| Method | Calls | Reads only | Generated | Switched on |
| --- | --- | --- | --- | --- |
| AddUser | createUser: POST /user | no | yes | no |
| AddUsersListInput | createUsersWithListInput: POST /user/createWithList | no | no | no |
| LoginUser | loginUser: GET /user/login | yes | yes | yes |
| LogoutUser | logoutUser: GET /user/logout | yes | yes | yes |
| FindUserName | getUserByName: GET /user/{username} | yes | yes | yes |
| ModifyUser | updateUser: PUT /user/{username} | no | yes | no |
| RemoveUser | deleteUser: DELETE /user/{username} | no | yes | no |

- AddUsersListInput is not generated and returns UNIMPLEMENTED: its body and the field user do not pair as one message.

A method that is generated and not switched on changes data and is not
listed under writes in bridge.yaml; it returns PERMISSION_DENIED.

## Messages

- petstore.pet.v1.Category pairs with the schema Category.
- petstore.pet.v1.Pet pairs with the schema Pet.
- petstore.pet.v1.Tag pairs with the schema Tag.
- petstore.store.v1.Order pairs with the schema Order.
- petstore.user.v1.User pairs with the schema User.